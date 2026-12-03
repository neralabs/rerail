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

/// `ch_item_head`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e8e0a5e0a7139d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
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

/// `uglycl_gate_run_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i702b8a3388910fbc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = ic9d4602055362e9e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9d4602055362e9e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7054678da36b5b17(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = idb9eb35dcb1b2178(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(15);
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i705a63ad11c9d8f5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i7dd88f0bf58798ac(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 48);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t10, 48);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vaddq_u32(t13[0], x3[0])]);
		let t15: R<1>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t15 = i34384edc517d1117(l, lid0, t8, x0, t14);
		}
		t9 = R([vbslq_u32(t8[0], t15[0], t9[0])]);
	}
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		t22 = R([vbslq_u32(t23[0], x3[0], t22[0])]);
	}
	{
		t22 = R([vbslq_u32(t24[0], t0[0], t22[0])]);
	}
	res = t22;
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70b8aec54171a4a2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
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
		let t9 = i53f84efd37c87b54(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = R([vbslq_u32(t2[0], t9[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70cdc4b64460dd88(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i3a009b85300785f3(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = i238eace50ba912d6(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_batch_out_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70ea9f68a0bb8a80(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = arg1.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<1>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 16];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
				let t9 = splat(if (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
				let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
				let t11: R<1> = R([vandq_u32(t10[0], live[0])]);
				if any(&t11) {
					let t12: u32;
					if (((x5.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t12 = 1u32;
					} else {
						t12 = 0u32;
					}
					let t13: u32;
					if (((x5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t13 = 2u32;
					} else {
						t13 = 0u32;
					}
					(arg2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((a1.wrapping_shl(2u32 as u32) | t12) | t13);
					(arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a2) { break; }
					x7 = (arg2.wrapping_add((a3.wrapping_add(x4.wrapping_mul(a2)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						(arg2.wrapping_add((72u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t14 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t15 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `wave_head_claim_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71571d4eb1978dfc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `consolidate_ranks_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i715b3cd9308ad984(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24: R<1> = R([vcltq_u32(t0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			i06e8b88b181df797(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27: R<1> = R([vcltq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i951cd31b1ec4a04a(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<1>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 16];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<1>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t43 = [0u32; 16];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i722995c195125eb2(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				t40 = i720604735fbce147(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48: R<1> = R([vmulq_u32(t47[0], t40[0])]);
			let t49: R<1> = R([vaddq_u32(t32[0], t48[0])]);
			let t50: R<1> = R([t49[0]]);
			let t51 = t30 + cat_w(t50, Z1);
			sta_u32(t51, t28, t0);
		}
		let t52 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58: R<1> = R([vaddq_u32(t54[0], t57[0])]);
		let t59 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vcltq_u32(t0[0], t60[0])]);
		let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = i155971bb4d3d76a8(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = if76647ba64daa2da(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = i62c20ef25663bf5f(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = i62c20ef25663bf5f(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75: R<1> = R([vaddq_u32(t71[0], t74[0])]);
			let t76: R<1>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 16];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = ibb398414e703c345(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = core::mem::transmute::<[u32; 16], R<1>>(t78);
			} else {
				t76 = iea67eccbc5506dda(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82: R<1> = R([vmulq_u32(t75[0], t76[0])]);
			let t83 = i6b7a29ce3dcd6b14(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
			let t86: R<1> = R([vaddq_u32(t66[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t64 + cat_w(t87, Z1);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71ad8730d9fcc6f8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	ib8755ce07427f821(l, lid0, live, x0, x1, x2);
}

/// `ukl_atomic_store`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71baa845be572bd0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0 as *mut u32).write_unaligned(x1);
}

/// `src_written`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71d79fde6fd70dcb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1: bool = false;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = 1i32 != 0;
	x2 = 0u32;
	loop {
		if !(x2 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x3 = i369924d78e255c9f(l, lid0, live, a0, x2);
		let mut t0: bool = x1;
		if t0 {
			let mut t1: bool = x3 == 8u32;
			if !t1 {
				t1 = x3 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x3 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x3 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x1 = t0;
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	x4 = (a0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x5;
		if !t5 {
			let t6 = i369924d78e255c9f(l, lid0, live, a0, x6);
			t5 = t6 == 32u32;
		}
		x5 = t5;
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let mut t8: bool = x1;
	if t8 {
		t8 = x4 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x4 == 2u32;
		if t10 {
			t10 = x5;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		let t12 = icc6aaa53443cdadb(l, lid0, live, x0);
		t11 = t12 <= 16u32;
	}
	res = t11;
	return res;
}

/// `kill_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i720604735fbce147(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t17 = [0u32; 16];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
			} else {
				t14 = id6c3322b79c14b0c(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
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

/// `wv_ends_here`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72c8acca3779576b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x1, x2, 0u32);
	let t1 = iefafc038501827ae(l, lid0, live, x0, (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t2 = ic848a1b9e59e9e96(l, lid0, live, x0, t1);
	res = i094ffa6fb960e195(l, lid0, live, t2);
	return res;
}

/// `merge_encplan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7332113cd3cbd3fe(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i210c3c697e56b993(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i210c3c697e56b993(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `docs_of_docs_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i735fd1e464b6e881(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i9a9e9f2b2c80da33(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9a9e9f2b2c80da33(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73e1d13887504bd3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
}

/// `wave_source_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73eb3fd03774fbb0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73eec1ad99fb691c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = idf3148b26d149f48(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i1c1d3c6607eb0156(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = i4e3a694d7d6e05b3(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cand_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73fe7fae7061f7b4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x4[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = ic583bb9fe90ae80b(l, lid0, t3, arg0, x1, x4);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t6[0], t2[0])]);
	}
	x6 = t2;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x6[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(0i32 as u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	if any(&t11) {
		let t13 = i28aea26baad6d7c8(l, lid0, t11, arg0, x2, x3, x6, &mut (*x5));
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `merge_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i743553fade9d434b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15 = Z1;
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = i869658fcd4733343(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 40);
		let t28 = i74984a7de449e320(l, lid0, live, t27);
		let t29 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(t0[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33 = i155971bb4d3d76a8(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i5d5533e93a7a17e1(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35: R<1> = R([vcltq_u32(t0[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			i67edf65a05b437e5(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
		let t44 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45: R<1> = R([vmulq_u32(t43[0], t44[0])]);
		let t46: R<1> = R([vcltq_u32(t0[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = i155971bb4d3d76a8(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			i2f73bddec5be57b1(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i155971bb4d3d76a8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 304);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t0[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i155971bb4d3d76a8(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					ie8b46ff15853b96b(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				if9b9070f606326e6(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `wv_port`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7448cbf4d2685ced(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i52fcb1c89286f0bd(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i2112f24cf52d6109(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	x7 = t1;
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], x7[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], x7[0])]);
	{
		let t7 = splat(2147483648u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8 = Z1;
		t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
	}
	res = R([vorrq_u32(x6[0], t4[0])]);
	return res;
}

/// `reach`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74908a7f52f26a19(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<2>) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1: R<1> = R([vandq_u32(t0[0], live[0])]);
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(4294967295u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7: R<1> = R([x2[0]]);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	let t8 = i00ebfe2efd1583b5(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `blooms_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74984a7de449e320(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = x0 + splat64(24u64);
		let t3 = lda_u32(t2, t1);
		let t4 = splat(x2);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t1 = R([vandq_u32(t1[0], t5[0])]);
		if !any(&t1) { break; }
		let t6: R<1>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, x2);
				t9[j] = t11;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			t6 = ib506404988dba191(l, lid0, t1, x0, x2);
		}
		let t12 = splat(16u32);
		let t13: R<1> = R([vceqq_u32(t6[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t1[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t1[0], t13[0])]);
		{
			let t17 = splat(1u32);
			t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
		}
		{
			t14 = R([vbslq_u32(t16[0], t0[0], t14[0])]);
		}
		let t18: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		x1 = R([vbslq_u32(t1[0], t18[0], x1[0])]);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74bcc09541c91d47(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 304);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 304);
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
		let t16 = i3fa94271c3808dcf(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 304);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 304);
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

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74f3e0b0081bc603(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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

/// `drop_parts_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74fbd7847cbcf020(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i1258c1a83ec70fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1258c1a83ec70fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_encwords_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7517a9f839c7b880(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = iffce67cb700a6c49(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iffce67cb700a6c49(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7565f67111ae4a23(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `cache_commit_commit_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75722d7f4327255e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i94de0586fcc07480(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i94de0586fcc07480(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i758422ee2f24cbc2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i530c0a62a65041a1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = iota(x8);
			let t36 = ic8e42795002328b7(l, lid0, t34, arg0, x1, x4, x7, t35, x6);
			let t37 = iffa54191b752b5a3(l, lid0, t34, t36.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t38: R<1>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 16];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t40[j] = t42;
				}
				t38 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				let t43 = splat64(x7 as usize as u64);
				let t44 = iota(x8);
				let t45 = splat(1u32);
				t38 = i5eb6b67aede8ef98(l, lid0, live, t43, t44, t45);
			}
			let t46 = ix_on(live, t38);
			x13 = ld_u32(x7 as *const u8, t46, 1);
			let t47 = i0f4f9439a8f8e9c9(l, lid0, live, arg0, x2, x13, x3);
			let t48: R<2>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t51 = [0u32; 32];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[16 + j] = (t54 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				t48 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t48;
			x16 = t32;
			let mut t55: bool = x10 == 1u32;
			if !t55 {
				t55 = x10 == 2u32;
			}
			if t55 {
				let t56: R<1>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t59 = [0u32; 16];
					let mut t60 = t57;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t58[j]);
						t59[j] = t61;
					}
					t56 = core::mem::transmute::<[u32; 16], R<1>>(t59);
				} else {
					let t62 = splat64(x1 as usize as u64);
					t56 = iad5df55d7c5124bd(l, lid0, live, t62, x9);
				}
				x17 = t56;
				let t63: R<2>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t67 = [0u32; 32];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t70 = i140bac435834a0e3(l, lid0, x1, t69, ((t65[16 + j] as u64) << 32 | t65[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t66[j]);
						t67[j] = vgetq_lane_u32::<0>(t70[0]);
						t67[16 + j] = vgetq_lane_u32::<0>(t70[1]);
					}
					t63 = core::mem::transmute::<[u32; 32], R<2>>(t67);
				} else {
					let t71 = iota(0u32);
					let t72: R<1> = R([vmulq_u32(t71[0], vdupq_n_u32(168))]);
					let t73: R<1> = R([vmulhiq_u32(t71[0], vdupq_n_u32(168))]);
					let t74 = cat_w(lo(t72), lo(t73));
					let t75 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t74;
					let t76 = cat_w(lo(t75), hi(t75));
					t63 = if15eec92dc387f5c(l, lid0, live, x1, t76, x15, x7, x8, x9);
				}
				x18 = t63;
				x19 = R([x18[0]]);
				let t77 = shr64(x18, 32u64 as u32);
				x20 = R([t77[0]]);
				let t78: R<1>;
				let t79 = bits(&live);
				if t79.count_ones() <= 2 {
					let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t82 = [0u32; 16];
					let mut t83 = t79;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t85 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t84, t80[j], t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t82);
				} else {
					let t86 = iota(0u32);
					let t87: R<1> = R([vmulq_u32(t86[0], vdupq_n_u32(168))]);
					let t88: R<1> = R([vmulhiq_u32(t86[0], vdupq_n_u32(168))]);
					let t89 = cat_w(lo(t87), lo(t88));
					let t90 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t89;
					let t91 = cat_w(lo(t90), hi(t90));
					t78 = i4233f30ef9952b84(l, lid0, live, t91, x20, x19);
				}
				x21 = t78;
				let mut t92 = live;
				loop {
					let t93 = splat(4294967295u32);
					let t94: R<1> = R([vcneq_u32(x21[0], t93[0])]);
					t92 = R([vandq_u32(t92[0], t94[0])]);
					if !any(&t92) { break; }
					let t95: R<1>;
					let t96 = bits(&t92);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t100 = [0u32; 16];
						let mut t101 = t96;
						while t101 != 0 {
							let j = t101.trailing_zeros() as usize;
							t101 &= t101 - 1;
							let t102: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t103 = i80ed2983b35b6e2b(l, lid0, x1, t102, ((t97[16 + j] as u64) << 32 | t97[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t98[j], t99[j]);
							t100[j] = vgetq_lane_u32::<0>(t103[0]);
						}
						t95 = core::mem::transmute::<[u32; 16], R<1>>(t100);
					} else {
						let t104 = iota(0u32);
						let t105: R<1> = R([vmulq_u32(t104[0], vdupq_n_u32(168))]);
						let t106: R<1> = R([vmulhiq_u32(t104[0], vdupq_n_u32(168))]);
						let t107 = cat_w(lo(t105), lo(t106));
						let t108 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t107;
						let t109 = cat_w(lo(t108), hi(t108));
						t95 = i039ab9986397a9a1(l, lid0, t92, x1, t109, x15, x7, x8, x9, x21);
					}
					let t110: R<1> = R([vandq_u32(t92[0], t95[0])]);
					{
						let t111 = ne64(x11, splat64(0u64));
						let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
						{
							let t113: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t114 = bits(&t112);
							if t114.count_ones() <= 2 {
								let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
								let t116 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
								let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
								let mut t119 = t114;
								while t119 != 0 {
									let j = t119.trailing_zeros() as usize;
									t119 &= t119 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], 1i32, t117[j], t118[j]);
								}
							} else {
								let t120 = splat64(x7 as usize as u64);
								let t121 = iota(x8);
								let t122 = splat(1i32 as u32);
								i530c0a62a65041a1(l, lid0, t112, t120, t121, x11, t113, t122, x17, x21);
							}
						}
						let t123 = x16;
						x16 = R([vsubq_u32(x16[0], t110[0])]);
					}
					let t124: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t125: R<1>;
					let t126 = bits(&t124);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t130 = [0u32; 16];
						let mut t131 = t126;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t133 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t132, t127[j], t128[j], t129[j]);
							t130[j] = vgetq_lane_u32::<0>(t133[0]);
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t130);
					} else {
						let t134 = iota(0u32);
						let t135: R<1> = R([vmulq_u32(t134[0], vdupq_n_u32(168))]);
						let t136: R<1> = R([vmulhiq_u32(t134[0], vdupq_n_u32(168))]);
						let t137 = cat_w(lo(t135), lo(t136));
						let t138 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t137;
						let t139 = cat_w(lo(t138), hi(t138));
						t125 = iaa488a4acb8e10e9(l, lid0, t124, t139, x20, x19, x21);
					}
					x21 = t125;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t140: R<2>;
					let t141 = bits(&live);
					if t141.count_ones() <= 2 {
						let t142 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t144 = [0u32; 32];
						let mut t145 = t141;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t147 = i140bac435834a0e3(l, lid0, x1, t146, ((t142[16 + j] as u64) << 32 | t142[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t143[j]);
							t144[j] = vgetq_lane_u32::<0>(t147[0]);
							t144[16 + j] = vgetq_lane_u32::<0>(t147[1]);
						}
						t140 = core::mem::transmute::<[u32; 32], R<2>>(t144);
					} else {
						let t148 = iota(0u32);
						let t149: R<1> = R([vmulq_u32(t148[0], vdupq_n_u32(168))]);
						let t150: R<1> = R([vmulhiq_u32(t148[0], vdupq_n_u32(168))]);
						let t151 = cat_w(lo(t149), lo(t150));
						let t152 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t151;
						let t153 = cat_w(lo(t152), hi(t152));
						t140 = if15eec92dc387f5c(l, lid0, live, x1, t153, x15, x7, x8, x9);
					}
					x23 = t140;
					x24 = R([x23[0]]);
					let t154 = shr64(x23, 32u64 as u32);
					x25 = R([t154[0]]);
					let t155: R<1>;
					let t156 = bits(&live);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t159 = [0u32; 16];
						let mut t160 = t156;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t162 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t161, t157[j], t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t162[0]);
						}
						t155 = core::mem::transmute::<[u32; 16], R<1>>(t159);
					} else {
						let t163 = iota(0u32);
						let t164: R<1> = R([vmulq_u32(t163[0], vdupq_n_u32(168))]);
						let t165: R<1> = R([vmulhiq_u32(t163[0], vdupq_n_u32(168))]);
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t155 = i4233f30ef9952b84(l, lid0, live, t168, x25, x24);
					}
					x26 = t155;
					let mut t169 = live;
					let mut t170 = Z1;
					loop {
						let t171 = splat(4294967295u32);
						let t172: R<1> = R([vcneq_u32(x26[0], t171[0])]);
						t169 = R([vandq_u32(vbicq_u32(t169[0], t170[0]), t172[0])]);
						if !any(&t169) { break; }
						let t173: R<1>;
						let t174 = bits(&t169);
						if t174.count_ones() <= 2 {
							let t175 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
							let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t178 = [0u32; 16];
							let mut t179 = t174;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t181 = i80ed2983b35b6e2b(l, lid0, x1, t180, ((t175[16 + j] as u64) << 32 | t175[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t176[j], t177[j]);
								t178[j] = vgetq_lane_u32::<0>(t181[0]);
							}
							t173 = core::mem::transmute::<[u32; 16], R<1>>(t178);
						} else {
							let t182 = iota(0u32);
							let t183: R<1> = R([vmulq_u32(t182[0], vdupq_n_u32(168))]);
							let t184: R<1> = R([vmulhiq_u32(t182[0], vdupq_n_u32(168))]);
							let t185 = cat_w(lo(t183), lo(t184));
							let t186 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t185;
							let t187 = cat_w(lo(t186), hi(t186));
							t173 = i039ab9986397a9a1(l, lid0, t169, x1, t187, x15, x7, x8, x9, x26);
						}
						let t188: R<1> = R([vandq_u32(t169[0], t173[0])]);
						if any(&t188) {
							let t189 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t188[0], t189[0], x22[0])]);
							t170 = R([vorrq_u32(t170[0], t188[0])]);
						}
						let t190: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t170[0])]);
						let t191: R<1>;
						let t192 = bits(&t190);
						if t192.count_ones() <= 2 {
							let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t195 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t196 = [0u32; 16];
							let mut t197 = t192;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t199 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t198, t193[j], t194[j], t195[j]);
								t196[j] = vgetq_lane_u32::<0>(t199[0]);
							}
							t191 = core::mem::transmute::<[u32; 16], R<1>>(t196);
						} else {
							let t200 = iota(0u32);
							let t201: R<1> = R([vmulq_u32(t200[0], vdupq_n_u32(168))]);
							let t202: R<1> = R([vmulhiq_u32(t200[0], vdupq_n_u32(168))]);
							let t203 = cat_w(lo(t201), lo(t202));
							let t204 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t203;
							let t205 = cat_w(lo(t204), hi(t204));
							t191 = iaa488a4acb8e10e9(l, lid0, t190, t205, x25, x24, x26);
						}
						x26 = t191;
					}
					let t206: R<1>;
					let t207 = bits(&live);
					if t207.count_ones() <= 2 {
						let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t209 = [0u32; 16];
						let mut t210 = t207;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t206 = core::mem::transmute::<[u32; 16], R<1>>(t209);
					} else {
						let t212 = splat64(x1 as usize as u64);
						t206 = i9b718872bf565273(l, lid0, live, t212, x9);
					}
					let t213: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t214: R<1> = R([vshrq_n_u32::<31>(t206[0])]);
					let t215: R<1> = R([vcneq_u32(t213[0], t214[0])]);
					let mut t216 = Z1;
					let t217: R<1> = R([vandq_u32(live[0], t215[0])]);
					let t218: R<1> = R([vbicq_u32(live[0], t215[0])]);
					{
						let t219 = splat(1u32);
						t216 = R([vbslq_u32(t217[0], t219[0], t216[0])]);
					}
					{
						t216 = R([vbslq_u32(t218[0], t32[0], t216[0])]);
					}
					x16 = t216;
				} else {
					let t220: R<1>;
					let t221 = bits(&live);
					if t221.count_ones() <= 2 {
						let t222 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t224 = [0u32; 16];
						let mut t225 = t221;
						while t225 != 0 {
							let j = t225.trailing_zeros() as usize;
							t225 &= t225 - 1;
							let t226: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t227 = ie3311545432d75b0(l, lid0, x1, t226, ((t222[16 + j] as u64) << 32 | t222[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t223[j]);
							t224[j] = vgetq_lane_u32::<0>(t227[0]);
						}
						t220 = core::mem::transmute::<[u32; 16], R<1>>(t224);
					} else {
						let t228 = iota(0u32);
						let t229: R<1> = R([vmulq_u32(t228[0], vdupq_n_u32(168))]);
						let t230: R<1> = R([vmulhiq_u32(t228[0], vdupq_n_u32(168))]);
						let t231 = cat_w(lo(t229), lo(t230));
						let t232 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t231;
						let t233 = cat_w(lo(t232), hi(t232));
						t220 = i576086d3134f1a1a(l, lid0, live, x1, t233, x15, x7, x8, x9);
					}
					let mut t234 = Z1;
					let t235: R<1> = R([vandq_u32(live[0], t220[0])]);
					let t236: R<1> = R([vbicq_u32(live[0], t220[0])]);
					{
						let t237 = splat(1u32);
						t234 = R([vbslq_u32(t235[0], t237[0], t234[0])]);
					}
					{
						t234 = R([vbslq_u32(t236[0], t32[0], t234[0])]);
					}
					x16 = t234;
				}
				let t238 = splat(1u32);
				let t239: R<1> = R([vceqq_u32(x16[0], t238[0])]);
				let t240 = ne64(x11, splat64(0u64));
				let t241: R<1> = R([vandq_u32(t239[0], t240[0])]);
				let t242: R<1> = R([vandq_u32(live[0], t241[0])]);
				{
					let t243 = bits(&t242);
					if t243.count_ones() <= 2 {
						let t244 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t246 = t243;
						while t246 != 0 {
							let j = t246.trailing_zeros() as usize;
							t246 &= t246 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t244[16 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t247 = splat64(x7 as usize as u64);
						let t248 = iota(x8);
						let t249 = splat(1i32 as u32);
						let t250 = splat(4294967295u32);
						i530c0a62a65041a1(l, lid0, t242, t247, t248, x11, x12, t249, t250, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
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

/// `st_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76407ef7fb0397e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	res = R([vaddq_u32(x0[0], t4[0])]);
	return res;
}

/// `ch_pattern_insert`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i764692aa7deb6730(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ie46e91091797adb7(l, lid0, live, x3, x4);
	x5 = t0 & x2.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x6 = x1.wrapping_add(8u32.wrapping_mul(x5));
		x7 = (x0.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned();
		x8 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			(x0.wrapping_add((x6 as u64) as usize) as *mut u32).write_unaligned(x3);
			(x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x4);
			res = 1i32 != 0;
			return res;
		}
		let mut t2: bool = x7 == x3;
		if t2 {
			t2 = x8 == x4;
		}
		if t2 {
			res = 0i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(1u32) & x2.wrapping_sub(1u32);
	}
	res
}

/// `drop_parts_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7648485110443d8e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

