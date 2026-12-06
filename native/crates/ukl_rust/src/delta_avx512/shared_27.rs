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

/// `wave_head_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e5d7464343b97d2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if97b19c99a907041(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if97b19c99a907041(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_level`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f046c052bf3b68c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<2> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z1; 6];
	let [mut x9, mut x15, mut x16] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3efa102eeb2d1d20(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = ia5cf6af0419e359e(l, lid0, live, arg0, x1, t10, x4, t1, x3);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t12 = live;
	let mut t13 = Z1;
	loop {
		let t14 = splat(x10);
		let t15: R<1> = R([vcltq_u32(t14[0], x7[0])]);
		t12 = R([vandq_u32(vbicq_u32(t12[0], t13[0]), t15[0])]);
		if !any(&t12) { break; }
		let mut t16 = Z1;
		let t17: R<1>;
		let t18 = bits(&t12);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t20 = [0u32; 16];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = i3268e3e4b94dcb0a(l, lid0, t12, t23, x6, t24);
		}
		x11 = t17;
		let t25: R<1>;
		let t26 = bits(&t12);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = ie3f59bb709e17b41(l, lid0, t12, t31, x11);
		}
		let t32: R<1>;
		let t33 = bits(&t12);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t35 = [0u32; 16];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i094ffa6fb960e195(l, lid0, splat(u32::MAX), t34[j]);
				t35[j] = if t37 { u32::MAX } else { 0 };
			}
			t32 = core::mem::transmute::<[u32; 16], R<1>>(t35);
		} else {
			t32 = i432ee795c44c84ee(l, lid0, t12, t25);
		}
		let t38: R<1> = R([vandq_u32(t12[0], t32[0])]);
		if any(&t38) {
			t13 = R([vorrq_u32(t13[0], t38[0])]);
		}
		let t39: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t16[0])]);
		if any(&t39) {
			let t40: R<1>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t43 = [0u32; 16];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t42[j]);
					t43[j] = t45;
				}
				t40 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t40 = iad5df55d7c5124bd(l, lid0, t39, t46, x11);
			}
			let t47 = splat(4294967295u32);
			let t48: R<1> = R([vceqq_u32(t40[0], t47[0])]);
			let t49: R<1> = R([vbicq_u32(t39[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51: R<1>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t54 = [0u32; 16];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = t56;
					}
					t51 = core::mem::transmute::<[u32; 16], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1501218a68f73c85(l, lid0, t49, t57, x11);
				}
				let t58 = splat(255u32);
				let t59: R<1> = R([vcneq_u32(t51[0], t58[0])]);
				t50 = R([vbslq_u32(t49[0], t59[0], t50[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t39[0], t50[0])]);
			let mut t61: R<1> = t50;
			if any(&t60) {
				let t62: R<1>;
				let t63 = bits(&t60);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t65 = [0u32; 16];
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t64[j]);
						t65[j] = t67;
					}
					t62 = core::mem::transmute::<[u32; 16], R<1>>(t65);
				} else {
					let t68 = splat64(x1 as usize as u64);
					t62 = ie3f59bb709e17b41(l, lid0, t60, t68, x11);
				}
				let t69 = splat(7u32);
				let t70: R<1> = R([vceqq_u32(t62[0], t69[0])]);
				t61 = R([vbslq_u32(t60[0], t70[0], t61[0])]);
			}
			let t71: R<1> = R([vandq_u32(t39[0], t61[0])]);
			if any(&t71) {
				t16 = R([vorrq_u32(t16[0], t71[0])]);
			}
			let t72: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t39[0], live[0]), t13[0]), t16[0])]);
			if any(&t72) {
				let t73: R<1>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t76 = [0u32; 16];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x1, t75[j]);
						t76[j] = t78;
					}
					t73 = core::mem::transmute::<[u32; 16], R<1>>(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = i7c06c1558ed043dc(l, lid0, t72, t79, x11);
				}
				let t80: R<1>;
				let t81 = bits(&t72);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
					let mut t83 = [0u32; 16];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), x2, t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t80 = core::mem::transmute::<[u32; 16], R<1>>(t83);
				} else {
					let t86 = splat64(x2 as usize as u64);
					t80 = id498eff907f92423(l, lid0, t72, t86, t73);
				}
				x12 = t80;
				let t87: R<1> = R([vceqq_u32(x12[0], t47[0])]);
				let t88: R<1> = R([vbicq_u32(t72[0], t87[0])]);
				let mut t89: R<1> = t87;
				if any(&t88) {
					let t90: R<1>;
					let t91 = bits(&t88);
					if t91.count_ones() <= 2 {
						let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t93 = [0u32; 16];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t92[j], 4u32);
							t93[j] = t95;
						}
						t90 = core::mem::transmute::<[u32; 16], R<1>>(t93);
					} else {
						let t96 = splat64(x2 as usize as u64);
						t90 = i5fc9e3d704c246fd(l, lid0, t88, t96, x12, 4u32);
					}
					let t97: R<1> = R([vceqq_u32(t90[0], t47[0])]);
					t89 = R([vbslq_u32(t88[0], t97[0], t89[0])]);
				}
				let t98: R<1> = R([vbicq_u32(t72[0], t89[0])]);
				let mut t99: R<1> = t89;
				if any(&t98) {
					let t100: R<1>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t103 = [0u32; 16];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t102[j], 4u32);
							t103[j] = t105;
						}
						t100 = core::mem::transmute::<[u32; 16], R<1>>(t103);
					} else {
						let t106 = splat64(x2 as usize as u64);
						t100 = i5fc9e3d704c246fd(l, lid0, t98, t106, x12, 4u32);
					}
					let t107: R<1>;
					let t108 = bits(&t98);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t100);
						let mut t110 = [0u32; 16];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x2, t109[j]);
							t110[j] = if t112 { u32::MAX } else { 0 };
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
					} else {
						let t113 = splat64(x2 as usize as u64);
						t107 = i34384edc517d1117(l, lid0, t98, t113, t100);
					}
					let t114: R<1> = R([vmvnq_u32(t107[0])]);
					t99 = R([vbslq_u32(t98[0], t114[0], t99[0])]);
				}
				let t115: R<1> = R([vandq_u32(t72[0], t99[0])]);
				if any(&t115) {
					t16 = R([vorrq_u32(t16[0], t115[0])]);
				}
				let t116: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t72[0], live[0]), t13[0]), t16[0])]);
				if any(&t116) {
					let t117: R<1>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
						let mut t120 = [0u32; 16];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t119[j]);
							t120[j] = t122;
						}
						t117 = core::mem::transmute::<[u32; 16], R<1>>(t120);
					} else {
						let t123 = splat64(x1 as usize as u64);
						t117 = iad5df55d7c5124bd(l, lid0, t116, t123, x11);
					}
					let t124 = splat(4u32);
					let t125: R<1> = R([vaddq_u32(t124[0], t117[0])]);
					let t126: R<1>;
					let t127 = bits(&t116);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(t125);
						let mut t129 = [0u32; 16];
						let mut t130 = t127;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t128[j]);
							t129[j] = t131;
						}
						t126 = core::mem::transmute::<[u32; 16], R<1>>(t129);
					} else {
						let t132 = splat64(x4 as usize as u64);
						t126 = i5eb6b67aede8ef98(l, lid0, t116, t132, t1, t125);
					}
					let t133 = ix_on(t116, t126);
					x13 = ld_u32(x4 as *const u8, t133, 1);
					let t134: R<1>;
					let t135 = bits(&t116);
					if t135.count_ones() <= 2 {
						let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
						let mut t137 = [0u32; 16];
						let mut t138 = t135;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t136[j]);
							t137[j] = t139;
						}
						t134 = core::mem::transmute::<[u32; 16], R<1>>(t137);
					} else {
						let t140 = splat64(x1 as usize as u64);
						t134 = i4e7f85ed6c92bde8(l, lid0, t116, t140, x11);
					}
					let t141 = splat(2u32);
					let t142: R<1> = R([vceqq_u32(t134[0], t141[0])]);
					let mut t143 = Z1;
					let t144: R<1> = R([vandq_u32(t116[0], t142[0])]);
					let t145: R<1> = R([vbicq_u32(t116[0], t142[0])]);
					if any(&t144) {
						let t146: R<1>;
						let t147 = bits(&t144);
						if t147.count_ones() <= 2 {
							let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t149 = [0u32; 16];
							let mut t150 = t147;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), x2, x3, t148[j]);
								t149[j] = t151;
							}
							t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = i0634ea037a392563(l, lid0, t144, t152, x3, x12);
						}
						t143 = R([vbslq_u32(t144[0], t146[0], t143[0])]);
					}
					{
						t143 = R([vbslq_u32(t145[0], t47[0], t143[0])]);
					}
					x14 = t143;
					let t153: R<1> = R([vceqq_u32(x14[0], t47[0])]);
					let t154 = splat(2147483648u32);
					let t155: R<1> = R([vandq_u32(x13[0], t154[0])]);
					let t156: R<1> = R([vcneq_u32(t155[0], t2[0])]);
					let t157: R<1> = R([vandq_u32(t153[0], t156[0])]);
					let t158: R<1> = R([vandq_u32(t116[0], t157[0])]);
					let mut t159: R<1> = t157;
					if any(&t158) {
						let t160: R<1>;
						let t161 = bits(&t158);
						if t161.count_ones() <= 2 {
							let t162 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t163 = [0u32; 16];
							let mut t164 = t161;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, x3, t162[j]);
								t163[j] = t165;
							}
							t160 = core::mem::transmute::<[u32; 16], R<1>>(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = ifb402c2fa5ac9eb6(l, lid0, t158, t166, x3, x12);
						}
						let t167: R<1> = R([vcneq_u32(t160[0], t47[0])]);
						t159 = R([vbslq_u32(t158[0], t167[0], t159[0])]);
					}
					let t168: R<1> = R([vandq_u32(t116[0], t159[0])]);
					if any(&t168) {
						let t169: R<1>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t172 = [0u32; 16];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, x3, t171[j]);
								t172[j] = t174;
							}
							t169 = core::mem::transmute::<[u32; 16], R<1>>(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = ifb402c2fa5ac9eb6(l, lid0, t168, t175, x3, x12);
						}
						let t176: R<1>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t179 = [0u32; 16];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, x3, t178[j]);
								t179[j] = t181;
							}
							t176 = core::mem::transmute::<[u32; 16], R<1>>(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = ifb402c2fa5ac9eb6(l, lid0, t168, t182, x3, x12);
						}
						let t183: R<2>;
						let t184 = bits(&t168);
						if t184.count_ones() <= 2 {
							let t185 = core::mem::transmute::<R<1>, [u32; 16]>(t176);
							let mut t186 = [0u32; 32];
							let mut t187 = t184;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, x3, t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[16 + j] = (t189 >> 32) as u32;
							}
							t183 = core::mem::transmute::<[u32; 32], R<2>>(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = ia11c67cc13ec0d66(l, lid0, t168, t190, x3, t176);
						}
						let t191: R<1>;
						let t192 = bits(&t168);
						if t192.count_ones() <= 2 {
							let t193 = core::mem::transmute::<R<2>, [u32; 32]>(t183);
							let mut t194 = [0u32; 16];
							let mut t195 = t192;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t193[16 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8);
								t194[j] = t196;
							}
							t191 = core::mem::transmute::<[u32; 16], R<1>>(t194);
						} else {
							t191 = i6cd760f636978dbc(l, lid0, t168, t183);
						}
						let t197 = splat(1u32);
						let t198: R<1> = R([vsubq_u32(t191[0], t197[0])]);
						let t199: R<2>;
						let t200 = bits(&t168);
						if t200.count_ones() <= 2 {
							let t201 = core::mem::transmute::<R<1>, [u32; 16]>(t169);
							let t202 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
							let t203 = core::mem::transmute::<R<1>, [u32; 16]>(t198);
							let mut t204 = [0u32; 32];
							let mut t205 = t200;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i303338d114a2f49b(l, lid0, splat(u32::MAX), arg0, x3, t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[16 + j] = (t207 >> 32) as u32;
							}
							t199 = core::mem::transmute::<[u32; 32], R<2>>(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = i91460ba8c7735c6c(l, lid0, t168, t208, x3, t169, x13, t198);
						}
						x15 = R(core::array::from_fn(|r| vbslq_u32(t168[0], t199[r], x15[r])));
					}
					let t209: R<1> = R([vbicq_u32(t116[0], t159[0])]);
					if any(&t209) {
						let t210: R<1> = R([vcneq_u32(x14[0], t47[0])]);
						let t211: R<1> = R([vandq_u32(t209[0], t210[0])]);
						if any(&t211) {
							let t212: R<2>;
							let t213 = bits(&t211);
							if t213.count_ones() <= 2 {
								let t214 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
								let mut t215 = [0u32; 32];
								let mut t216 = t213;
								while t216 != 0 {
									let j = t216.trailing_zeros() as usize;
									t216 &= t216 - 1;
									let t217 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, x3, t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[16 + j] = (t218 >> 32) as u32;
								}
								t212 = core::mem::transmute::<[u32; 32], R<2>>(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = ia11c67cc13ec0d66(l, lid0, t211, t219, x3, x14);
							}
							x16 = t212;
							let t220 = addrs_w(x16, t211);
							let t221: R<1>;
							let t222 = bits(&t211);
							if t222.count_ones() <= 2 {
								let t223 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let mut t224 = [0u32; 16];
								let mut t225 = t222;
								while t225 != 0 {
									let j = t225.trailing_zeros() as usize;
									t225 &= t225 - 1;
									let t226 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t223[16 + j] as u64) << 32 | t223[j] as u64) as usize as *const u8);
									t224[j] = t226;
								}
								t221 = core::mem::transmute::<[u32; 16], R<1>>(t224);
							} else {
								t221 = i6cd760f636978dbc(l, lid0, t211, x16);
							}
							let t227 = splat(1u32);
							let t228: R<1> = R([vsubq_u32(t221[0], t227[0])]);
							let t229: R<2>;
							let t230 = bits(&t211);
							if t230.count_ones() <= 2 {
								let t231 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let t232 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
								let t233 = core::mem::transmute::<R<1>, [u32; 16]>(t228);
								let mut t234 = [0u32; 32];
								let mut t235 = t230;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t231[16 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t232[j], t233[j]);
									let t237: u64 = t236 as u64;
									t234[j] = t237 as u32;
									t234[16 + j] = (t237 >> 32) as u32;
								}
								t229 = core::mem::transmute::<[u32; 32], R<2>>(t234);
							} else {
								t229 = ida10d64194e4ab8c(l, lid0, t211, x16, x13, t228);
							}
							x15 = R(core::array::from_fn(|r| vbslq_u32(t211[0], t229[r], x15[r])));
						}
						let t238: R<1> = R([vbicq_u32(t209[0], t210[0])]);
						if any(&t238) {
							let t239: R<1>;
							let t240 = bits(&t238);
							if t240.count_ones() <= 2 {
								let t241 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
								let mut t242 = [0u32; 16];
								let mut t243 = t240;
								while t243 != 0 {
									let j = t243.trailing_zeros() as usize;
									t243 &= t243 - 1;
									let t244 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t241[j]);
									t242[j] = t244;
								}
								t239 = core::mem::transmute::<[u32; 16], R<1>>(t242);
							} else {
								let t245 = splat64(x1 as usize as u64);
								t239 = i4e7f85ed6c92bde8(l, lid0, t238, t245, x11);
							}
							let t246: R<1>;
							let t247 = bits(&t238);
							if t247.count_ones() <= 2 {
								let mut t248 = [0u32; 16];
								let mut t249 = t247;
								while t249 != 0 {
									let j = t249.trailing_zeros() as usize;
									t249 &= t249 - 1;
									let t250 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t248[j] = t250;
								}
								t246 = core::mem::transmute::<[u32; 16], R<1>>(t248);
							} else {
								let t251 = splat64(x4 as usize as u64);
								t246 = i5eb6b67aede8ef98(l, lid0, t238, t251, t1, t141);
							}
							let t252 = ix_on(t238, t246);
							let t253 = ld_u32(x4 as *const u8, t252, 1);
							let t254: R<1>;
							let t255 = bits(&t238);
							if t255.count_ones() <= 2 {
								let t256 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
								let t257 = core::mem::transmute::<R<1>, [u32; 16]>(t239);
								let t258 = core::mem::transmute::<R<1>, [u32; 16]>(t253);
								let mut t259 = [0u32; 16];
								let mut t260 = t255;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
									let t262 = i754bee682957cf06(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = core::mem::transmute::<[u32; 16], R<1>>(t259);
							} else {
								t254 = ib7942784f7b0431c(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
							}
							let t263: R<1>;
							let t264 = bits(&t238);
							if t264.count_ones() <= 2 {
								let t265 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
								let mut t266 = [0u32; 16];
								let mut t267 = t264;
								while t267 != 0 {
									let j = t267.trailing_zeros() as usize;
									t267 &= t267 - 1;
									let t268 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t265[j], 1u32);
									t266[j] = t268;
								}
								t263 = core::mem::transmute::<[u32; 16], R<1>>(t266);
							} else {
								let t269 = splat64(x2 as usize as u64);
								t263 = i5fc9e3d704c246fd(l, lid0, t238, t269, x12, 1u32);
							}
							let t270 = splat(1u32);
							let t271: R<1> = R([vsubq_u32(t263[0], t270[0])]);
							let t272 = splat64(arg0 as usize as u64);
							let t273 = i82db13a05fa554d4(l, lid0, t238, t272, t254, x13, t271);
							x15 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t273[r], x15[r])));
						}
					}
					let t274 = lt64s(x9, x15);
					let t275: R<1> = R([vandq_u32(t116[0], t274[0])]);
					{
						x9 = R(core::array::from_fn(|r| vbslq_u32(t275[0], x15[r], x9[r])));
					}
				}
			}
		}
		let t276: R<1> = R([vbicq_u32(vandq_u32(t12[0], live[0]), t13[0])]);
		let t277 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `consolidate_encruns_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f4e5cf883cf1fcc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i5bd6b9983b6b9c9e(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `wv_grp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f829264230fdf43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: &mut R<1>, x5: &mut R<2>, x6: &mut R<1>, x7: &mut R<2>, x8: &mut R<1>) -> R<1> {
	let [mut x9, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x4) = t0;
	let t1 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x6) = t1;
	let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	(*x8) = t2;
	let t3 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
	let t6 = splat(8u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8: R<1> = R([vaddq_u32(t3[0], t7[0])]);
	let t9 = ix_on(live, t8);
	let t10 = ld_u64(x0 as *const u8, t9, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t10[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
	let t11 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t12 = splat(7u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14: R<1> = R([vmulq_u32(t6[0], t13[0])]);
	let t15: R<1> = R([vaddq_u32(t11[0], t14[0])]);
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x0 as *const u8, t16, 1);
	(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0].0[r])));
	if ((x3) == (6u32)) {
		res = Z1;
		return res;
	}
	let t18 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t19 = Z1;
	let t20: R<1> = R([vaddq_u32(x2[0], t19[0])]);
	let t21: R<1> = R([vmulq_u32(t6[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(t18[0], t21[0])]);
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x0 as *const u8, t23, 1);
	let t25 = t24 & splat64(2i64 as u64);
	x9 = ne64(t25, splat64(0i64 as u64));
	let t26 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t27: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t28: R<1> = R([vmulq_u32(t6[0], t27[0])]);
	let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	x10 = R([t31[0]]);
	let t32 = splat(1u32);
	let t33: R<1> = R([vceqq_u32(x10[0], t32[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	{
		let t35: R<1> = R([vshrq_n_u32::<31>(x9[0])]);
		(*x4) = R([vbslq_u32(t34[0], t35[0], (*x4)[0])]);
	}
	let t36: R<1> = R([vbicq_u32(live[0], t33[0])]);
	{
		let t37 = splat(2u32);
		let t38: R<1> = R([vceqq_u32(x10[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(t36[0], t38[0])]);
		{
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			(*x8) = R([vbslq_u32(t39[0], t40[0], (*x8)[0])]);
		}
		let t41: R<1> = R([vbicq_u32(t36[0], t38[0])]);
		{
			let t42 = eq64((*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
			let t43: R<1> = R([vandq_u32(x9[0], t42[0])]);
			let t44: R<1> = R([vmvnq_u32(t43[0])]);
			let t45: R<1> = R([vandq_u32(t41[0], t44[0])]);
			{
				let t46: R<1> = R([vshrq_n_u32::<31>(x9[0])]);
				(*x4) = R([vbslq_u32(t45[0], t46[0], (*x4)[0])]);
				let t47 = splat(if 1i32 != 0 { 1 } else { 0 });
				(*x6) = R([vbslq_u32(t45[0], t47[0], (*x6)[0])]);
			}
		}
	}
	let mut t48 = Z1;
	let t49: R<1> = R([vandq_u32(live[0], (*x4)[0])]);
	let t50: R<1> = R([vbicq_u32(live[0], (*x4)[0])]);
	{
		t48 = R([vbslq_u32(t49[0], t32[0], t48[0])]);
	}
	{
		t48 = R([vbslq_u32(t50[0], t19[0], t48[0])]);
	}
	let mut t51 = Z1;
	let t52: R<1> = R([vandq_u32(live[0], (*x6)[0])]);
	let t53: R<1> = R([vbicq_u32(live[0], (*x6)[0])]);
	{
		t51 = R([vbslq_u32(t52[0], t32[0], t51[0])]);
	}
	{
		t51 = R([vbslq_u32(t53[0], t19[0], t51[0])]);
	}
	res = R([vaddq_u32(t48[0], t51[0])]);
	return res;
}

/// `wv_ends_here`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f91336f2336839a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x1, x2, 0u32);
	let t1 = i6c26bb9a131a7cc4(l, lid0, live, x0, (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t2 = ic848a1b9e59e9e96(l, lid0, live, x0, t1);
	res = i094ffa6fb960e195(l, lid0, live, t2);
	return res;
}

/// `probe_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f93f05bd9060bb2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(172u64);
	let t3 = lda_u32(t2, live);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], x1[0])]);
	let t6: R<1> = R([vaddq_u32(t3[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t1 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f957aeb28b2d1c9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = i673f6d7ea0c50633(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i55db01af5e119f11(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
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

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fb247a44eee1e74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fc6a1c04d26b83e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iaf134c135859aca2(l, lid0, live, x0, &mut (*x1), x2);
	res = i1fb3a5771bc99bc8(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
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

/// `wv_xfits_but`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fe7579ef1fe0921(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x6);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x6);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			let t19 = splat(x6);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x7 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<1> = R([x7[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 120);
			let t32 = splat(x6);
			let t33 = i207e83a83be27c4a(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 120);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 120);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
			let t40 = splat(4u32);
			let t41: R<1> = R([vaddq_u32(x7[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t39 + cat_w(t42, Z1);
			let t44 = lda_u32(t43, t27);
			let t45: R<1> = R([vshlq_u32(t44[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t46 = splat(255u32);
			let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
			let t48 = i207e83a83be27c4a(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50: R<1> = R([vandq_u32(t27[0], t49[0])]);
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		let t52: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t52) {
			let t53 = splat(x6);
			let t54: R<1> = R([vcneq_u32(t53[0], x5[0])]);
			let t55: R<1> = R([vandq_u32(t52[0], t54[0])]);
			let mut t56: R<1> = t54;
			if any(&t55) {
				let t57: R<1>;
				let t58 = bits(&t55);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i72d6b5eb232a9d4f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t59[j], x6);
						t60[j] = vgetq_lane_u32::<0>(t62[0]);
					}
					t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
				} else {
					let t63 = splat(x6);
					t57 = i3038287087618044(l, lid0, t55, x0b, x0i, x1, t63);
				}
				t56 = R([vbslq_u32(t55[0], t57[0], t56[0])]);
			}
			let t64: R<1> = R([vandq_u32(t52[0], t56[0])]);
			let mut t65: R<1> = t56;
			if any(&t64) {
				let t66 = ix_on(t64, t1);
				let t67 = ld_u64(x0b as *const u8, t66, 120);
				let t68 = ix_on(t64, t1);
				let t69 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t68, 120);
				let t70 = splat(x6);
				let t71 = i207e83a83be27c4a(l, lid0, t64, t67, t69, x2, x3, x4, t70);
				let t72 = splat(x6);
				let t73 = i62f3a55d2a0ac36b(l, lid0, t64, x0b, x0i, x1, t72);
				let t74 = ne64(t71, t73);
				t65 = R([vbslq_u32(t64[0], t74[0], t65[0])]);
			}
			let t75: R<1> = R([vandq_u32(t52[0], t65[0])]);
			{
				let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t75[0], t76[0], res[0])]);
				live = R([vbicq_u32(live[0], t75[0])]);
			}
		}
		let t77: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t78 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t79 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t79[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ff23ecfa78ca21a(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 176] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 176] = [0u8; 176];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = ic5ea95a42490b92f(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 176]).read_unaligned();
	return res;
}

/// `layer_kept`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70182bbd39eccf8d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut R<1>, x3: &mut R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, 216u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat(216u32);
			t8 = ia794f45399d118eb(l, lid0, live, t7, t14);
		}
		x4 = t8;
		let t15 = Z1;
		let t16: R<1> = R([vceqq_u32(x4[0], t15[0])]);
		let t17 = splat(8u32.wrapping_mul(x1.wrapping_add(1u32)));
		let t18: R<1> = R([vcgtq_u32(t17[0], x4[0])]);
		let t19: R<1> = R([vorrq_u32(t16[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22 = ix_on(live, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 80);
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let mut t27 = [0u32; 16];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, 216u32, 1u32);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
			} else {
				let t30 = splat(216u32);
				t24 = i9b1c3f4b861184ea(l, lid0, live, t23, t30, 1u32);
			}
			let t31 = splat(8u32.wrapping_mul(x1));
			x5 = R([vaddq_u32(t24[0], t31[0])]);
			let t32 = ix_on(live, t0);
			let t33 = ld_u64(x0b as *const u8, t32, 80);
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t38 = [0u32; 16];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t34 = ia794f45399d118eb(l, lid0, live, t33, x5);
			}
			x6 = t34;
			let t41: R<1> = R([vceqq_u32(x6[0], t15[0])]);
			let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t42[0], t43[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			if any(&live) {
				let t44 = ix_on(live, t0);
				let t45 = ld_u64(x0b as *const u8, t44, 80);
				let t46: R<1>;
				let t47 = bits(&live);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t50 = [0u32; 16];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
						t50[j] = t52;
					}
					t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t46 = i9b1c3f4b861184ea(l, lid0, live, t45, x5, 1u32);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t46[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t53: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], x6[0])]);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t53[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t54 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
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

/// `chains_aggs_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70609791ac8f502f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i66cbcdea38c251b5(l, lid0, live, arg0, arg2);
		x13 = 0u32;
		x14 = 0u32;
		loop {
			if !(x14 < x12) { break; }
			x13 = x13.wrapping_add((x11.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x14)).wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned());
			let t11 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		x15 = 2560u32.wrapping_add(24u32.wrapping_mul(x12)).wrapping_add(7u32) & (!7u32);
		let t12 = i13d2d51d43a9d28e(l, lid0, live, arg5, 11u32, x15.wrapping_add(176u32.wrapping_mul(x13)) as u64);
		if !(t12) {
			return;
		}
		x16 = 0u32;
		x17 = 0u32;
		loop {
			if !(x17 < x12) { break; }
			x18 = 2560u32.wrapping_add(24u32.wrapping_mul(x17));
			(x11.wrapping_add((x18.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x16);
			x16 = x16.wrapping_add((x11.wrapping_add((x18.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned());
			let t13 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		(x11.wrapping_add(584usize) as *mut u32).write_unaligned(x15);
		(x11.wrapping_add(588usize) as *mut u32).write_unaligned(x13);
	}
}

/// `wv_cemit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i707cc5f7a52687d1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<2>, x8: R<1>, mut x9: R<1>) -> R<1> {
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(x3) {
		res = i3ec39ff1abd81295(l, lid0, live, x0b, x0i, x1, x4, x5, x7, x8, x9);
		return res;
	}
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = i6b371e870e33c626(l, lid0, live, t2, x1);
	let t4 = splat(1u32);
	x10 = R([vsubq_u32(t3[0], t4[0])]);
	let t5 = i3038287087618044(l, lid0, live, x0b, x0i, x1, x10);
	let t6: R<1> = R([vmvnq_u32(t5[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 120);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 120);
		let t13 = i8397c2d7e5343f27(l, lid0, t7, t10, t12, x2, x6, x4, x10);
		let t14 = i43464a657fad9625(l, lid0, t7, x0b, x0i, x1, x10);
		let t15 = eq64(t13, t14);
		t8 = R([vbslq_u32(t7[0], t15[0], t8[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t16) {
		let t17: R<1>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t25 = [0u32; 16];
			let mut t26 = t18;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t19[j], t20[j], t21[j] as i32, ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t24[j]);
				t25[j] = t27;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t17 = i3ec39ff1abd81295(l, lid0, t16, x0b, x0i, x1, x4, x5, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t16[0], t17[0], x9[0])]);
	}
	let t28 = i3284d9b292b42180(l, lid0, live, x0b, x0i, x1);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	let mut t30: R<1> = t28;
	if any(&t29) {
		let t31: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t32: R<1>;
		let t33 = bits(&t29);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
			let mut t36 = [0u32; 16];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t34[j], 2u32, t35[j] as i32);
				t36[j] = t38;
			}
			t32 = core::mem::transmute::<[u32; 16], R<1>>(t36);
		} else {
			let t39 = splat(2u32);
			t32 = ib7942784f7b0431c(l, lid0, t29, x0b, x0i, x2, t39, t31);
		}
		let t40 = if2202bc3cd8e73b0(l, lid0, t29, x0b, x0i, x1, x2, t32, x6, x4);
		let t41: R<1> = R([vmvnq_u32(t40[0])]);
		t30 = R([vbslq_u32(t29[0], t41[0], t30[0])]);
	}
	let t42: R<1> = R([vandq_u32(live[0], t30[0])]);
	if any(&t42) {
		let t43 = splat(1073741824u32);
		let t44: R<1> = R([vorrq_u32(x4[0], t43[0])]);
		let t45: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t46: R<1>;
		let t47 = bits(&t42);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t54 = [0u32; 16];
			let mut t55 = t47;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t48[j], t49[j], t50[j] as i32, ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
				t54[j] = t56;
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t54);
		} else {
			t46 = i3ec39ff1abd81295(l, lid0, t42, x0b, x0i, x1, t44, t45, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t42[0], t46[0], x9[0])]);
	}
	res = x9;
	return res;
}

/// `fx_hi`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7081941516efe9cd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3e0b48153e3edc2e(l, lid0, live, x0, x1);
	let t1 = ia35c1c522885adbd(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		t2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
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

/// `wv_cout`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i715cd3d7acf11951(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i56973b8133cddeb0(l, lid0, live, x0, x1, x2, x3, x4);
	let t1 = splat64(x1 as usize as u64);
	let t2 = i5fc9e3d704c246fd(l, lid0, live, t1, t0, 4u32);
	res = R([vandq_u32(t2[0], vdupq_n_u32(7u32))]);
	return res;
}

/// `entry_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71630803d8011a34(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = t0 + cat_w(t3, Z1);
	res = lda_u16(t4, live);
	return res;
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

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7231b2e1624b4914(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = [[0u8; 208]; 16];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t9 = i802454d4e888592b(l, lid0, t4, t8);
		}
		let t15: R<1> = R([vaddq_u32(t9[0], x2[0])]);
		let t16: R<2>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t20 = [0u32; 32];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[16 + j] = vgetq_lane_u32::<0>(t22[1]);
			}
			t16 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = ifcc406ae282bdf4e(l, lid0, t4, t6, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		res = R([vbslq_u32(t4[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x1b as *const u8, t25, 80);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t31);
		} else {
			t27 = i2af5ae17bf97d19d(l, lid0, live, t26, x2);
		}
		let t34: R<1> = R([vmvnq_u32(t27[0])]);
		let t35: R<1> = R([vbicq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 80);
			let t39: R<1>;
			let t40 = bits(&t35);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t38);
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t43 = [0u32; 16];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
					t43[j] = t45 as u32;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				t39 = i04388703f7e34912(l, lid0, t35, t38, x2);
			}
			let t46 = splat(0i32 as u32);
			let t47: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t39[0]), vreinterpretq_s32_u32(t46[0]))]);
			t36 = R([vbslq_u32(t35[0], t47[0], t36[0])]);
		}
		let t48: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t49 = splat(4294967295u32);
			res = R([vbslq_u32(t48[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t48[0])]);
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t50, 80);
			let t52 = ix_on(live, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 80);
			let t54 = ix_on(live, t0);
			let t55 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t54, 80);
			let t56 = i24006945483ce4f6(l, lid0, live, x0, t51, t53, x2, t55);
			let t57 = core::mem::transmute::<R<1>, [u32; 16]>(live);
			for j in 0..16 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x4 = i73db4e1a9f328985(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
			let mut t58 = live;
			loop {
				let t59 = splat(4294967295u32);
				let t60: R<1> = R([vcneq_u32(x4[0], t59[0])]);
				t58 = R([vandq_u32(t58[0], t60[0])]);
				if !any(&t58) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t61 = t58;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t62, 80);
					let t64 = splat(x6);
					let t65: R<1> = R([vcltq_u32(t64[0], t63[0])]);
					let t66: R<1> = R([vandq_u32(t65[0], x5[0])]);
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t67 = splat(x6);
					let t68 = ic4134684a6deac3e(l, lid0, t61, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t67);
					let t69 = ix_on(t61, t0);
					let t70 = ld_u64(x1b as *const u8, t69, 80);
					let t71: R<2>;
					let t72 = bits(&t61);
					if t72.count_ones() <= 2 {
						let t73 = core::mem::transmute::<R<2>, [u32; 32]>(t70);
						let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t75 = [0u32; 32];
						let mut t76 = t72;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[16 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x6);
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[16 + j] = (t78 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 32], R<2>>(t75);
					} else {
						let t79 = splat(x6);
						t71 = ida10d64194e4ab8c(l, lid0, t61, t70, x2, t79);
					}
					let t80 = eq64(t68, t71);
					x5 = R([vbslq_u32(t61[0], t80[0], x5[0])]);
					let t81: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t82 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t83: R<1> = R([vandq_u32(t58[0], x5[0])]);
				{
					res = R([vbslq_u32(t83[0], x4[0], res[0])]);
					live = R([vbicq_u32(live[0], t83[0])]);
				}
				let t84: R<1> = R([vandq_u32(t58[0], live[0])]);
				x4 = i73db4e1a9f328985(l, lid0, t84, x3.as_mut_ptr() as *const u8, 0u32);
				t58 = R([vandq_u32(t58[0], live[0])]);
			}
			if any(&live) {
				let t85 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t85[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wave_seed_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i729983fb14a9afa4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id6ed5cdb6623b172(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id6ed5cdb6623b172(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_ordered`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72ab192a562ec65d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8f44aee08e46e8f5(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z1;
	res = R([vcneq_u32(t4[0], t5[0])]);
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72b07e6ed00a2552(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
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
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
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

/// `wv_xknown`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72d6b5eb232a9d4f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc74e0efb45e3bd0(l, lid0, live, x1, x2);
	x4 = (a0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	if ((x4) == (1u32)) {
		let t0 = i8407bdd35e619786(l, lid0, live, x0, x2);
		let t1 = splat(4294967295u32);
		res = R([vcneq_u32(t0[0], t1[0])]);
		return res;
	}
	let mut t2: bool = x4 == 2u32;
	if t2 {
		t2 = ((a0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == a1;
	}
	if t2 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = id042711a209e12bd(l, lid0, live, a0, x3);
	res = splat(if t3 { u32::MAX } else { 0 });
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i730ff9f0933b731c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i64eda2be7e4e2e2d(l, lid0, live, a0, 1u32);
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

/// `keys_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73380b2fb1bbd127(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 216]; 16] {
	let mut x1 = [[0u8; 216]; 16];
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 216]; 16] = [[0u8; 216]; 16];
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 216));
	x2 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
	let t6 = t5 + splat64(24u64);
	x3 = lda_u32(t6, live);
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(x5);
		let t9: R<1> = R([vcltq_u32(t8[0], x3[0])]);
		t7 = R([vandq_u32(t7[0], t9[0])]);
		if !any(&t7) { break; }
		let mut t10 = Z1;
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 48);
		let t13: R<1>;
		let t14 = bits(&t7);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t12);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t13 = ib506404988dba191(l, lid0, t7, t12, x5);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vcneq_u32(t13[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t7[0], t20[0])]);
		if any(&t21) {
			t10 = R([vorrq_u32(t10[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t10[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t3);
			let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 48);
			let t25 = ix_on(t22, t1);
			let t26 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t25, 216);
			let t27: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t28: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			let t32: R<1> = R([vshlq_n_u32::<5>(t26[0])]);
			let t33: R<1> = R([vshrq_n_u32::<27>(t26[0])]);
			let t34 = cat_w(t32, t33);
			let t35 = t31 + t34;
			let t36: R<1>;
			let t37 = bits(&t22);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t24);
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
				let mut t40 = [0u32; 16];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x5, ((t39[16 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8);
					t40[j] = t42;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				t36 = i4b513513f7fb3c00(l, lid0, t22, t24, x5, t35);
			}
			x6 = t36;
			x7 = R([vceqq_u32(x6[0], x2[0])]);
			x8 = 0u32;
			let mut t43 = t22;
			loop {
				let t44 = splat(x8);
				let t45: R<1> = R([vcltq_u32(t44[0], x6[0])]);
				let t46: R<1> = R([vandq_u32(t45[0], x7[0])]);
				t43 = R([vandq_u32(t43[0], t46[0])]);
				if !any(&t43) { break; }
				let t47 = ix_on(t43, t1);
				let t48 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t47, 216);
				let t49: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
				let t50: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
				let t51 = cat_w(lo(t49), lo(t50));
				let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t51;
				let t53 = cat_w(lo(t52), hi(t52));
				let t54: R<1> = R([vshlq_n_u32::<5>(t48[0])]);
				let t55: R<1> = R([vshrq_n_u32::<27>(t48[0])]);
				let t56 = cat_w(t54, t55);
				let t57 = t53 + t56;
				let t58 = t57 + splat64((x8 as u64).wrapping_mul(4u64));
				let t59 = lda_u32(t58, t43);
				let t60 = splat(x8);
				let t61: R<1> = R([vceqq_u32(t59[0], t60[0])]);
				x7 = R([vbslq_u32(t43[0], t61[0], x7[0])]);
				let t62: R<1> = R([vandq_u32(t43[0], live[0])]);
				let t63 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t64: R<1> = R([vorrq_u32(x4[0], x7[0])]);
			x4 = R([vbslq_u32(t22[0], t64[0], x4[0])]);
			let t65 = ix_on(t22, t1);
			let t66 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t65, 216);
			let t67: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t68: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t69 = cat_w(lo(t67), lo(t68));
			let t70 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t69;
			let t71 = cat_w(lo(t70), hi(t70));
			let t72: R<1> = R([vshlq_n_u32::<2>(t66[0])]);
			let t73: R<1> = R([vshrq_n_u32::<30>(t66[0])]);
			let t74 = cat_w(t72, t73);
			let t75 = t71 + t74;
			sta_u32(t75, t22, t19);
			let t76 = ix_on(t22, t1);
			let t77 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t76, 216);
			let t78 = t77;
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(t77[0], t79[0])]);
			let t81 = words1(t1);
			stj_u32(t22, t80, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 216));
			let t82: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t83: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t84 = cat_w(lo(t82), lo(t83));
			let t85 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t84;
			let t86 = cat_w(lo(t85), hi(t85));
			let t87: R<1> = R([vshlq_n_u32::<2>(t78[0])]);
			let t88: R<1> = R([vshrq_n_u32::<30>(t78[0])]);
			let t89 = cat_w(t87, t88);
			let t90 = t86 + t89;
			sta_u32(t90, t22, x6);
		}
		let t91: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t92 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t93 = splat(8u32);
	let t94: R<1> = R([vcleq_u32(x2[0], t93[0])]);
	let t95: R<1> = R([vmvnq_u32(x4[0])]);
	let t96: R<1> = R([vandq_u32(t94[0], t95[0])]);
	let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
	if any(&t97) {
		x9 = 0u32;
		let mut t98 = t97;
		loop {
			let t99 = splat(x9);
			let t100: R<1> = R([vcltq_u32(t99[0], x2[0])]);
			t98 = R([vandq_u32(t98[0], t100[0])]);
			if !any(&t98) { break; }
			let t101 = ix_on(t98, t1);
			let t102 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t101, 216);
			let t103: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t104: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t105 = cat_w(lo(t103), lo(t104));
			let t106 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t105;
			let t107 = cat_w(lo(t106), hi(t106));
			let t108: R<1> = R([vshlq_n_u32::<5>(t102[0])]);
			let t109: R<1> = R([vshrq_n_u32::<27>(t102[0])]);
			let t110 = cat_w(t108, t109);
			let t111 = t107 + t110;
			let t112 = t111 + splat64((x9 as u64).wrapping_mul(4u64));
			let t113 = splat(x9);
			sta_u32(t112, t98, t113);
			let t114: R<1> = R([vandq_u32(t98[0], live[0])]);
			let t115 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t116 = ix_on(t97, t1);
		let t117 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t116, 216);
		let t118: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
		let t119: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
		let t120 = cat_w(lo(t118), lo(t119));
		let t121 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t120;
		let t122 = cat_w(lo(t121), hi(t121));
		let t123: R<1> = R([vshlq_n_u32::<2>(t117[0])]);
		let t124: R<1> = R([vshrq_n_u32::<30>(t117[0])]);
		let t125 = cat_w(t123, t124);
		let t126 = t122 + t125;
		sta_u32(t126, t97, t93);
		let t127 = ix_on(t97, t1);
		let t128 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t127, 216);
		let t129 = t128;
		let t130 = splat(1u32);
		let t131: R<1> = R([vaddq_u32(t128[0], t130[0])]);
		let t132 = words1(t1);
		stj_u32(t97, t131, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t132[j] as usize * 216));
		let t133: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
		let t134: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
		let t135 = cat_w(lo(t133), lo(t134));
		let t136 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t135;
		let t137 = cat_w(lo(t136), hi(t136));
		let t138: R<1> = R([vshlq_n_u32::<2>(t129[0])]);
		let t139: R<1> = R([vshrq_n_u32::<30>(t129[0])]);
		let t140 = cat_w(t138, t139);
		let t141 = t137 + t140;
		sta_u32(t141, t97, x2);
	}
	let t142 = ix_on(live, t1);
	let t143 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t142, 216);
	let t144 = words1(t1);
	stj_u32(live, t143, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as *mut u8).add(t144[j] as usize * 216));
	x10 = 0u32;
	let mut t145 = live;
	loop {
		let t146 = splat(x10);
		let t147: R<1> = R([vcltq_u32(t146[0], x3[0])]);
		t145 = R([vandq_u32(t145[0], t147[0])]);
		if !any(&t145) { break; }
		let mut t148 = Z1;
		let t149 = ix_on(t145, t3);
		let t150 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t149, 48);
		let t151: R<1>;
		let t152 = bits(&t145);
		if t152.count_ones() <= 2 {
			let t153 = core::mem::transmute::<R<2>, [u32; 32]>(t150);
			let mut t154 = [0u32; 16];
			let mut t155 = t152;
			while t155 != 0 {
				let j = t155.trailing_zeros() as usize;
				t155 &= t155 - 1;
				let t156 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, x10);
				t154[j] = t156;
			}
			t151 = core::mem::transmute::<[u32; 16], R<1>>(t154);
		} else {
			t151 = ib506404988dba191(l, lid0, t145, t150, x10);
		}
		x11 = t151;
		let t157 = splat(1u32);
		let t158: R<1> = R([vandq_u32(x11[0], t157[0])]);
		let t159: R<1> = R([vceqq_u32(t158[0], t0[0])]);
		let t160: R<1> = R([vandq_u32(t145[0], t159[0])]);
		if any(&t160) {
			t148 = R([vorrq_u32(t148[0], t160[0])]);
		}
		let t161: R<1> = R([vbicq_u32(vandq_u32(t145[0], live[0]), t148[0])]);
		if any(&t161) {
			let t162 = ix_on(t161, t1);
			let t163 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t162, 216);
			let t164: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t165: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t166 = cat_w(lo(t164), lo(t165));
			let t167 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t166;
			let t168 = cat_w(lo(t167), hi(t167));
			let t169: R<1> = R([vshlq_n_u32::<2>(t163[0])]);
			let t170: R<1> = R([vshrq_n_u32::<30>(t163[0])]);
			let t171 = cat_w(t169, t170);
			let t172 = t168 + t171;
			sta_u32(t172, t161, x11);
			let t173 = ix_on(t161, t3);
			let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 48);
			let t175 = ix_on(t161, t1);
			let t176 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t175, 216);
			let t177: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t178: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t179 = cat_w(lo(t177), lo(t178));
			let t180 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t179;
			let t181 = cat_w(lo(t180), hi(t180));
			let t182: R<1> = R([vshlq_n_u32::<5>(t176[0])]);
			let t183: R<1> = R([vshrq_n_u32::<27>(t176[0])]);
			let t184 = cat_w(t182, t183);
			let t185 = t181 + t184;
			let t186: R<1>;
			let t187 = bits(&t161);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 32]>(t174);
				let t189 = core::mem::transmute::<R<2>, [u32; 32]>(t185);
				let mut t190 = [0u32; 16];
				let mut t191 = t187;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t188[16 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8, x10, ((t189[16 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t186 = core::mem::transmute::<[u32; 16], R<1>>(t190);
			} else {
				t186 = i4b513513f7fb3c00(l, lid0, t161, t174, x10, t185);
			}
			let t193 = ix_on(t161, t1);
			let t194 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t193, 216);
			let t195: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t196: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t197 = cat_w(lo(t195), lo(t196));
			let t198 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t197;
			let t199 = cat_w(lo(t198), hi(t198));
			let t200: R<1> = R([vshlq_n_u32::<2>(t194[0])]);
			let t201: R<1> = R([vshrq_n_u32::<30>(t194[0])]);
			let t202 = cat_w(t200, t201);
			let t203 = t199 + t202;
			sta_u32(t203, t161, t186);
			let t204 = ix_on(t161, t1);
			let t205 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t204, 216);
			let t206 = t205;
			let t207: R<1> = R([vaddq_u32(t205[0], t157[0])]);
			let t208 = words1(t1);
			stj_u32(t161, t207, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t208[j] as usize * 216));
		}
		let t209: R<1> = R([vandq_u32(t145[0], live[0])]);
		let t210 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t211 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t211[j] as usize * 216));
	x12 = 0u32;
	let mut t212 = live;
	loop {
		let t213 = splat(x12);
		let t214: R<1> = R([vcltq_u32(t213[0], x3[0])]);
		t212 = R([vandq_u32(t212[0], t214[0])]);
		if !any(&t212) { break; }
		let t215 = ix_on(t212, t1);
		let t216 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t215, 216);
		let t217 = ix_on(t212, t3);
		let t218 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t217, 48);
		let t219 = t218 + splat64(12u64);
		let t220 = lda_u32(t219, t212);
		let t221: R<1> = R([vcneq_u32(t220[0], t0[0])]);
		let t222: R<1> = R([vandq_u32(t212[0], t221[0])]);
		let mut t223: R<1> = t221;
		if any(&t222) {
			let t224 = ix_on(t222, t3);
			let t225 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t224, 48);
			let t226: R<1>;
			let t227 = bits(&t222);
			if t227.count_ones() <= 2 {
				let t228 = core::mem::transmute::<R<2>, [u32; 32]>(t225);
				let mut t229 = [0u32; 16];
				let mut t230 = t227;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t228[16 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, x12);
					t229[j] = t231;
				}
				t226 = core::mem::transmute::<[u32; 16], R<1>>(t229);
			} else {
				t226 = ib506404988dba191(l, lid0, t222, t225, x12);
			}
			let t232 = splat(32u32);
			let t233: R<1> = R([vceqq_u32(t226[0], t232[0])]);
			t223 = R([vbslq_u32(t222[0], t233[0], t223[0])]);
		}
		let mut t234 = Z1;
		let t235: R<1> = R([vandq_u32(t212[0], t223[0])]);
		let t236: R<1> = R([vbicq_u32(t212[0], t223[0])]);
		{
			let t237 = splat(1u32);
			t234 = R([vbslq_u32(t235[0], t237[0], t234[0])]);
		}
		{
			t234 = R([vbslq_u32(t236[0], t0[0], t234[0])]);
		}
		let t238: R<1> = R([vaddq_u32(t216[0], t234[0])]);
		let t239 = words1(t1);
		stj_u32(t212, t238, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t239[j] as usize * 216));
		let t240: R<1> = R([vandq_u32(t212[0], live[0])]);
		let t241 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t242 = ix_on(live, t1);
	let t243 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t242, 216);
	let t244 = ix_on(live, t3);
	let t245 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t244, 48);
	let t246 = t245 + splat64(12u64);
	let t247 = lda_u32(t246, live);
	let t248 = splat(3u32);
	let t249: R<1> = R([vceqq_u32(t247[0], t248[0])]);
	let mut t250 = Z1;
	let t251: R<1> = R([vandq_u32(live[0], t249[0])]);
	let t252: R<1> = R([vbicq_u32(live[0], t249[0])]);
	{
		t250 = R([vbslq_u32(t251[0], x2[0], t250[0])]);
	}
	{
		t250 = R([vbslq_u32(t252[0], t0[0], t250[0])]);
	}
	let t253: R<1> = R([vaddq_u32(t243[0], t250[0])]);
	let t254 = words1(t1);
	stj_u32(live, t253, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t254[j] as usize * 216));
	for j in 0..16 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)) as *const [u8; 216]).read_unaligned(); } }
	return res;
}

