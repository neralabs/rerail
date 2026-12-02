//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i129d2bda71099435(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = 0u32;
		return res;
	}
	let t0 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x3 = (a1.wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned() as u32;
	let mut t1: bool = !a2;
	if !t1 {
		t1 = x3 != 92u32;
	}
	if t1 {
		let t2: u32;
		if ((x3) < (128u32)) {
			t2 = 1u32;
		} else {
			let t3: u32;
			if ((x3) < (224u32)) {
				t3 = 2u32;
			} else {
				let t4: u32;
				if ((x3) < (240u32)) {
					t4 = 3u32;
				} else {
					t4 = 4u32;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		x4 = t2;
		(x2 as *mut u32).write_unaligned(x3);
		x5 = 1u32;
		loop {
			let mut t5: bool = x5 < x4;
			if t5 {
				t5 = (x1 as *const u32).read_unaligned() < a0;
			}
			if !t5 { break; }
			let t6 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
			(x2 as *mut u32).write_unaligned((x2 as *const u32).read_unaligned() | ((a1.wrapping_add((t6 as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(8u32.wrapping_mul(x5) as u32));
			let t7 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
		return res;
	}
	let t8 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x6 = (a1.wrapping_add((t8 as u64) as usize) as *const u8).read_unaligned() as u32;
	let t9: u32 = match x6 { 34u32 => 0u32, 92u32 => 1u32, 110u32 => 2u32, 116u32 => 3u32, 114u32 => 4u32, 117u32 => 5u32, _ => 6u32 };
	't10: {
		if t9 <= 0u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 34u32, x2);
			return res;
		}
		if t9 <= 1u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
			return res;
		}
		if t9 <= 2u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 10u32, x2);
			return res;
		}
		if t9 <= 3u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 9u32, x2);
			return res;
		}
		if t9 <= 4u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 13u32, x2);
			return res;
		}
		if t9 <= 5u32 {
			x7 = i92b5538626bfea90(l, lid0, live, x0, x1);
			let t11: u32;
			if ((x7) == (4294967295u32)) {
				t11 = 4294967295u32;
			} else {
				t11 = id3f687ad0e2f3038(l, lid0, live, x7, x2);
			}
			res = t11;
			return res;
		}
		if t9 <= 6u32 {
			let t12 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_sub(1u32));
			res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
			return res;
		}
	}
	res
}

/// `clif_bloom_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1338ada4d665977c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	x6 = x4.wrapping_shr(0u64 as u32) as u32;
	x7 = x6 & 63u32;
	x8 = 1u64;
	x9 = x8.wrapping_shl(((x7 & 63u32) as u64) as u32);
	x10 = x5 | x9;
	x11 = x4.wrapping_shr(6u64 as u32) as u32;
	x12 = x11 & 63u32;
	x13 = 1u64;
	x14 = x13.wrapping_shl(((x12 & 63u32) as u64) as u32);
	x15 = x10 | x14;
	x16 = x4.wrapping_shr(12u64 as u32) as u32;
	x17 = x16 & 63u32;
	x18 = 1u64;
	x19 = x18.wrapping_shl(((x17 & 63u32) as u64) as u32);
	x20 = x15 | x19;
	x21 = x4.wrapping_shr(18u64 as u32) as u32;
	x22 = x21 & 63u32;
	x23 = 1u64;
	x24 = x23.wrapping_shl(((x22 & 63u32) as u64) as u32);
	x25 = x20 | x24;
	x26 = x4.wrapping_shr(24u64 as u32) as u32;
	x27 = x26 & 63u32;
	x28 = 1u64;
	x29 = x28.wrapping_shl(((x27 & 63u32) as u64) as u32);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `merge_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13402133c7ee092b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(8usize), 1u32);
	}
}

/// `enc_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1349e2d1a87d51e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) -> [u8; 184] {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 184];
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	let t0 = i51ca57f8c0a59267(l, lid0, live, x0, x2);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 72); }
	if any(&live) { core::ptr::copy(x3, (x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u8, 104); }
	let t1 = ied48224a11c59d7f(l, lid0, live, a0, 32u32, a1, a2);
	((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t1);
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
	return res;
}

/// `ukl_word_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i134b55065fae8a2a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1i[0]]);
	let t1 = splat64(x0.wrapping_add(x1b as usize) as usize as u64) + cat_w(t0, Z1);
	res = cat_w(lo(t1), hi(t1));
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1366affbeb57666d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = i4bde28e73024b731(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i80bbb10da8387740(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `names_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i136ea06dd9e1af0a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z1;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = i5d05aeab48c00782(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i61ac4058412499c8(l, lid0, live, t1, x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = splat(42u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vorrq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vshrq_n_u32::<31>(t8[0])]);
	let t10 = iota(0u32);
	let t11 = words1(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14: R<1> = R([vtstq_u32(t13[0], t13[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t14[0])]);
	let mut t16: R<1> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18: R<1> = R([vcgeq_u32(x2[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i14d878c2e7022f9c(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t21 = iac7ee742989db496(l, lid0, t19, x0, x1);
			}
			t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
		}
		t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
	}
	let t27: R<1> = R([vshrq_n_u32::<31>(t16[0])]);
	let t28 = words1(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<1> = R([vmulq_u32(t10[0], vdupq_n_u32(56))]);
	let t31: R<1> = R([vmulhiq_u32(t10[0], vdupq_n_u32(56))]);
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i3353cb63d218ba0b(l, lid0, live, t29, x1, t34);
	let t36: R<1> = R([vshrq_n_u32::<31>(t35[0])]);
	let t37 = words1(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `wv_crows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13a2fef9f00fbee4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	x2 = cat_w(lo(t8), Z1);
	let t9: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t10 = splat(1u32);
	let t11: R<1> = R([vaddq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vmulq_u32(t0[0], t11[0])]);
	let t13: R<1> = R([vaddq_u32(t5[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = sx64(t15);
	x3 = x2 + t16;
	let t17 = eq64(x2, x3);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	{
		let t19 = Z1;
		res = R([vbslq_u32(t18[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t20 = lt64s(splat64(0i64 as u64), x2);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(live[0], t20[0])]);
		let t23: R<1> = R([vbicq_u32(live[0], t20[0])]);
		{
			t21 = R([vbslq_u32(t22[0], t10[0], t21[0])]);
		}
		{
			let t24 = Z1;
			t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
		}
		let t25 = lt64s(splat64(0i64 as u64), x3);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
		{
			t26 = R([vbslq_u32(t27[0], t10[0], t26[0])]);
		}
		{
			let t29 = Z1;
			t26 = R([vbslq_u32(t28[0], t29[0], t26[0])]);
		}
		let t30: R<1> = R([vaddq_u32(t21[0], t26[0])]);
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_stc_u32`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i141271410434e329(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = splat(3u32);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([x2i[0]]);
		let t10 = splat64(x2b as usize as u64) + cat_w(t9, Z1);
		let t11: R<1> = R([t10[0]]);
		let t12: R<2> = R([t8[0], t8[0]]);
		let t13 = x1 & t12;
		let t14 = splat64(x0 as usize as u64) + t13;
		sta_u32(t14, t8, t11);
	}
	let t15: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t16 = bits(&t15);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x2i);
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t17[8 + j] as u64) << 32 | t17[j] as u64, (x2b as *const u8).wrapping_add((t18[j] as usize).wrapping_mul(1)) as usize as u64, 32u32);
			}
		} else {
			let t20: R<1> = R([x2i[0]]);
			let t21 = splat64(x2b as usize as u64) + cat_w(t20, Z1);
			let t22 = cat_w(lo(t21), hi(t21));
			idc328a181d061374(l, lid0, t15, x0, x1, t22, 32u32);
		}
	}
}

/// `k0_pass_stmts_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14282b078e1ed8b7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, x2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	x10 = 0u32;
	x11 = 0u32;
	loop {
		if !(x11 < x9) { break; }
		x10 = x10.wrapping_add((x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	(x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(x10);
	res = x9;
	return res;
}

/// `consolidate_place_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i143b8cfdfc6ceaf0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i2e8a740feb0b898f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia88c326129157283(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	iaeff9aafc8e252e3(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `delta_runs_slots`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i146fdf561b41165f(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14b461351522eb6d(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia893664ddfd44c29(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `rr_leaf`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14d878c2e7022f9c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if9974456b211fede(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ief41f95d6ccb89c5(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = ief41f95d6ccb89c5(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10: R<1> = R([vceqq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `delta_group_scan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14e38df6703a19c8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	loop {
		if !(x7 < x2) { break; }
		x8 = x3.wrapping_add(x7);
		let t1 = iota(x8);
		let t2 = splat(x2);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(8 * r))));
			} else {
				let mut t8 = Z1;
				if ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32(x0 as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x9 = t4;
		let t13 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t14 = iota(0u32);
		x10_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x10_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x2) as u64)) {
		} else if ((x8) as u64 + 7) < ((x2) as u64) {
			let t15: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
			let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t17 = words1(t16);
			stjf_u32(t15, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		} else {
			let t18 = splat(x2);
			let t19: R<1> = R([vcltq_u32(t1[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
				let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t23 = words1(t22);
				stj_u32(t20, t21, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
			}
		}
		x6 = R([vaddq_u32(x6[0], x10_4[0])]);
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14eaa9677bd50713(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
}

/// `sk_rank_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14f3a14b315b983d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t0 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	let t1 = i29557fe04999b2a7(l, lid0, live, x3);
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

/// `st_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1501218a68f73c85(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(255u32);
	res = R([vandq_u32(t4[0], t5[0])]);
	return res;
}

/// `wave_join_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15044d88b0b8d543(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ib23c8af41955c588(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib23c8af41955c588(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `atoms_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15093de6593da407(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u64) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = if4f8b1f886891105(l, lid0, splat(u32::MAX), x0, 80u32, 8u32);
	x4 = ib4824771414547f4(l, lid0, splat(u32::MAX), x0, 48u32);
	x5 = (x2 as u32) & x4;
	loop {
		if !(((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
		x5 = x5.wrapping_add(1u32) & x4;
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2.wrapping_shr(32u64 as u32) as u32);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u32).write_unaligned(x1.wrapping_add(1u32));
}

/// `ukl_tg_barrier_device`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1524a186ede64168(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i158451c689b16b66(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if9974456b211fede(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i2b2f8c7926160f8b(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = i2b2f8c7926160f8b(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `delta_sort_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15b47feaab53df79(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(64u32);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
}

/// `enc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15d30632f339c270(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 184);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(84u64 as usize) as *const u8, t5, 184);
	let t7: R<1> = R([vaddq_u32(t6[0], x1[0])]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t8, 184);
	let t10: R<1> = R([vmulq_u32(t7[0], t9[0])]);
	let t11: R<1> = R([vaddq_u32(t10[0], x2[0])]);
	let t12 = splat(4u32);
	let t13: R<1> = R([vmulq_u32(t12[0], t11[0])]);
	let t14: R<1> = R([vaddq_u32(t4[0], t13[0])]);
	let t15: R<1> = R([t14[0]]);
	let t16 = t2 + cat_w(t15, Z1);
	let t17 = lda_u32(t16, live);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t18, 184);
	let mut t20x = [0u32; 8];
	let mut t20y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t20x.as_mut_ptr().add(8 * r), t17[r]); vst1q_u32(t20y.as_mut_ptr().add(8 * r), t19[r]); }
	for j in 0..8 { t20x[j] = (t20x[j] as u32).checked_rem(t20y[j] as u32).unwrap_or(0) as u32; }
	res = R([vld1q_u32(t20x.as_ptr().add(0))]);
	return res;
}

/// `merge_stats_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15e70509e5525f46(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i56dd51b4131eaad8(l, lid0, live, t0.as_ptr(), x8);
		t4 = i98854e79d964f87d(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wv_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16b06a9db8e3491d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if ((x1) == (2u32)) {
		res = i8ebc453f0db6e1bb(l, lid0, live, x0, x2, x3);
		return res;
	}
	if ((x1) == (3u32)) {
		let t0 = ia4c1d4f3cd918378(l, lid0, live, x0);
		let t1: u32;
		if (((x3).wrapping_add(1u32)) < (t0)) {
			t1 = x3.wrapping_add(1u32);
		} else {
			t1 = 4294967295u32;
		}
		res = splat(t1);
		return res;
	}
	res = splat(4294967295u32);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16b54f199ba73658(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i23fa898e87babca6(l, lid0, live, x0, x1);
	let t0 = i3190d2aeec91e013(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i9d717b69ec7f538a(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words1(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words1(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words1(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words1(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = i62d8bbccd25488cd(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words1(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = splat64(x0 as usize as u64);
		let t19 = i315cf881aa9a2649(l, lid0, live, t18, t17);
		let t20 = words1(t2);
		stj_u32(live, t19, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t20[j] as usize * 80));
		let t21 = ix_on(live, t2);
		let t22 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 80);
		let t23 = idb16c44b2d552bb4(l, lid0, live, x2);
		let t24 = splat(t23);
		let t25: R<1> = R([vaddq_u32(t22[0], t24[0])]);
		let t26 = words1(t2);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t28 = words1(t2);
		stj_u32(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t28[j] as usize * 80));
		let t29 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t30 = words1(t2);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t32 = words1(t2);
		stj_u64(live, t31, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t32[j] as usize * 80));
		let t33 = splat64(0u64);
		let t34 = words1(t2);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t34[j] as usize * 80));
		let t35 = Z1;
		let t36 = words1(t2);
		stj_u32(live, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t37 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t38 = words1(t2);
	stj_u8(live, t37, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 80));
	let t39 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t40 = words1(t2);
	stj_u64(live, t39, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t40[j] as usize * 80));
	let t41 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t42 = words1(t2);
	stj_u64(live, t41, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t42[j] as usize * 80));
	let t43 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t44 = words1(t2);
	stj_u64(live, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t44[j] as usize * 80));
	let t45 = ix_on(live, t2);
	let t46 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t45, 80);
	let t47 = i802454d4e888592b(l, lid0, live, t46);
	let t48 = words1(t2);
	stj_u32(live, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t48[j] as usize * 80));
	let t49 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t50 = words1(t2);
	stj_u32(live, t49, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t50[j] as usize * 80));
	let t51 = ix_on(live, t2);
	let t52 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t51, 80);
	let t53 = Z1;
	let t54: R<1> = R([vcneq_u32(t52[0], t53[0])]);
	let t55 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
	let t56: R<1> = R([vandq_u32(t54[0], t55[0])]);
	let mut t57 = Z2;
	let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
	let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
	{
		let t60 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t57 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t60[r], t57[r])));
	}
	{
		let t61 = splat64(0u64);
		t57 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t61[r], t57[r])));
	}
	let t62 = words1(t2);
	stj_u64(live, t57, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t62[j] as usize * 80));
	let t63 = if298084b9426c423(l, lid0, live, x2);
	let t64 = splat(t63);
	let t65 = words1(t2);
	stj_u32(live, t64, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t65[j] as usize * 80));
	let t66 = ix_on(live, t2);
	let t67 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t66, 80);
	let t68 = t67 + splat64(4u64);
	let t69 = lda_u32(t68, live);
	let t70 = splat(64u32);
	let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
	let t72: R<1> = R([vcneq_u32(t71[0], t53[0])]);
	let mut t73 = Z1;
	let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
	let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
	if any(&t74) {
		let t76 = ix_on(t74, t2);
		let t77 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t76, 80);
		let t78 = t77 + splat64(208u64);
		let t79 = lda_u32(t78, t74);
		t73 = R([vbslq_u32(t74[0], t79[0], t73[0])]);
	}
	{
		let t80 = splat(4294967295u32);
		t73 = R([vbslq_u32(t75[0], t80[0], t73[0])]);
	}
	let t81 = words1(t2);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t81[j] as usize * 80));
	let t82 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t83 = words1(t2);
	stj_u32(live, t82, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t83[j] as usize * 80));
	let t84 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t85 = words1(t2);
	stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t85[j] as usize * 80));
	let t86 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t87 = words1(t2);
	stj_u64(live, t86, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t87[j] as usize * 80));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `merge_encruns_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1708e1f60cdf005e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i4fd9b0f3fa8da009(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4fd9b0f3fa8da009(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `wv_held_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1722bd79e5698aa1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: R<1>, x8: R<1>) -> R<1> {
	let mut x10 = [[0u8; 184]; 8];
	let mut x13: u32 = 0;
	let [mut x9, mut x11, mut x12] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x9 = i6b371e870e33c626(l, lid0, live, t0, x7);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x8[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t1[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat64(arg0 as usize as u64);
		let t5 = ib2b2d3ebf762a722(l, lid0, live, t4, x8);
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
		let t7 = splat(2u32);
		let t8: R<1> = R([vcltq_u32(x9[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], x9[0], t9[0])]);
		}
		{
			t9 = R([vbslq_u32(t11[0], t7[0], t9[0])]);
		}
		let t12 = iota(0u32);
		let t13 = words1(t12);
		stj_u32(live, t9, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t13[j] as usize * 184));
		let t14 = splat64(1u64.wrapping_shl(4u64 as u32));
		let t15 = words1(t12);
		stj_u64(live, t14, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t15[j] as usize * 184));
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x9[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let t19 = iota(x6);
			let t20 = i7ea3287ac39f5f29(l, lid0, t18, arg0, x1, x2, x3, x4, x5, t19, x7, 0u32);
			let t21 = words1(t12);
			stj_u64(t18, t20, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t21[j] as usize * 184));
		}
		let t22 = splat(1u32);
		let t23: R<1> = R([vcgtq_u32(x9[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = iota(x6);
			let t26 = i7ea3287ac39f5f29(l, lid0, t24, arg0, x1, x2, x3, x4, x5, t25, x7, 1u32);
			let t27 = words1(t12);
			stj_u64(t24, t26, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t27[j] as usize * 184));
		}
		x11 = i8fb7ca1be2b8b898(l, lid0, live, x10.as_mut_ptr() as *const u8, 0u32);
		let mut t28 = live;
		loop {
			let t29: R<1> = R([vcneq_u32(x11[0], t1[0])]);
			t28 = R([vandq_u32(t28[0], t29[0])]);
			if !any(&t28) { break; }
			x12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x13 = 2u32;
			let mut t30 = t28;
			loop {
				let t31 = splat(x13);
				let t32: R<1> = R([vcltq_u32(t31[0], x9[0])]);
				let t33: R<1> = R([vandq_u32(t32[0], x12[0])]);
				t30 = R([vandq_u32(t30[0], t33[0])]);
				if !any(&t30) { break; }
				let t34 = splat64(arg0 as usize as u64);
				let t35 = splat(x13);
				let t36 = i726eb9c947aab882(l, lid0, t30, t34, x8, x11, t35);
				let t37 = iota(x6);
				let t38 = i7ea3287ac39f5f29(l, lid0, t30, arg0, x1, x2, x3, x4, x5, t37, x7, x13);
				let t39 = eq64(t36, t38);
				x12 = R([vbslq_u32(t30[0], t39[0], x12[0])]);
				let t40: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t41 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			let t42: R<1> = R([vandq_u32(t28[0], x12[0])]);
			{
				res = R([vbslq_u32(t42[0], x11[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t43: R<1> = R([vandq_u32(t28[0], live[0])]);
			x11 = i8fb7ca1be2b8b898(l, lid0, t43, x10.as_mut_ptr() as *const u8, 0u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t1[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `delta_wide`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `runs_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1795bd3a2d78c4bf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	ifdd0dc4f49de63e6(l, lid0, live, x0, x1, x2);
}

/// `ic_run_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17b04bd68410dd2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) >= ((x0.wrapping_add(16usize) as *const u32).read_unaligned())) {
		t0 = ic222c997abfacc75(l, lid0, live, x0);
	} else {
		let t1 = ibe3b12774145c74b(l, lid0, live, x0);
		let t2 = i889334a4d0167dda(l, lid0, live, x2);
		let t3 = i8c3f977d400ef2df(l, lid0, live, t1, (x1 as u64).wrapping_mul(x2 as u64), t2);
		t0 = t3 as u32;
	}
	res = t0;
	return res;
}

/// `merge_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17d1fa98efb6b65a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = iedf8a56e6a84bc79(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iedf8a56e6a84bc79(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17d75b1609337e35(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: R<1> = R([x2[0]]);
	let t7 = t5 + cat_w(t6, Z1);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
		x3 = R([vbslq_u32(t12[0], t14[0], x3[0])]);
		x4 = R([vbslq_u32(t12[0], x3[0], x4[0])]);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words1(x4);
					t21[j] = x4_j as u32;
					x4 = regs1(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 56);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: R<1> = R([x4[0]]);
			let t28 = t26 + cat_w(t27, Z1);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t24[0], t31[0])]);
			t15 = R([vandq_u32(t15[0], t32[0])]);
			if !any(&t15) { break; }
			let t33: R<1> = R([vandq_u32(t15[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t12[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t12[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t12[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
		} else {
			t47 = i10dfb54ebaf6a1b2(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t47[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t47[0], x4[0])]);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x4[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(t42[0], t56[0])]);
		{
			res = R([vbslq_u32(t57[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 56);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t65);
		} else {
			t60 = i44b6451f94dd9343(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t68 = splat(4294967295u32);
		let t69: R<1> = R([vceqq_u32(x6[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
		{
			res = R([vbslq_u32(t70[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72: R<1> = R([vcgeq_u32(x6[0], t71[0])]);
			let t73 = splat(56320u32);
			let t74: R<1> = R([vcltq_u32(x6[0], t73[0])]);
			let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 56);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 56);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 56);
			let t92: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t93: R<1> = R([t92[0]]);
			let t94 = t91 + cat_w(t93, Z1);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 56);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 56);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 16]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t111);
				} else {
					t106 = i10dfb54ebaf6a1b2(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114: R<1> = R([vceqq_u32(x7[0], t68[0])]);
				let mut t115 = Z1;
				let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
				let t117: R<1> = R([vbicq_u32(t99[0], t114[0])]);
				{
					t115 = R([vbslq_u32(t116[0], t68[0], t115[0])]);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 56);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 8]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 8], R<1>>(t126);
					} else {
						t121 = i44b6451f94dd9343(l, lid0, t117, t119, t120, x7);
					}
					t115 = R([vbslq_u32(t117[0], t121[0], t115[0])]);
				}
				x8 = t115;
				let t129: R<1> = R([vcgeq_u32(x8[0], t73[0])]);
				let t130 = splat(57344u32);
				let t131: R<1> = R([vcltq_u32(x8[0], t130[0])]);
				let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t99[0], t132[0])]);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t133[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t134: R<1> = R([vsubq_u32(x6[0], t71[0])]);
					let t135: R<1> = R([vshlq_u32(t134[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t136 = splat(65536u32);
					let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
					let t138: R<1> = R([vsubq_u32(x8[0], t73[0])]);
					let t139: R<1> = R([vaddq_u32(t137[0], t138[0])]);
					res = R([vbslq_u32(t133[0], t139[0], res[0])]);
					live = R([vbicq_u32(live[0], t133[0])]);
				}
			}
			if any(&live) {
				let t140: R<1>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 8], R<1>>(t143);
				} else {
					t140 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], t140[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], t140[0])]);
				{
					t146 = R([vbslq_u32(t147[0], x6[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], t68[0], t146[0])]);
				}
				res = R([vbslq_u32(live[0], t146[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wave_semi_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17e0a0ebcda13dac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z1; 2];
	let mut x16 = Z2;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16: R<1> = R([vcneq_u32(t15[0], t12[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i0d700bd18d5b9dc8(l, lid0, live, x11, t18, x12, x10, x14, 3u32);
			let t19 = splat(4294967295u32);
			let t20: R<1> = R([vceqq_u32(x15[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = i71629b61aa638a77(l, lid0, live, x11, x12, x10, x14);
				let mut t23 = Z2;
				let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
				let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
				if any(&t24) {
					let t26: R<2>;
					let t27 = bits(&t24);
					if t27.count_ones() <= 2 {
						let mut t28 = [0u32; 16];
						let mut t29 = t27;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							let t30 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t31: u64 = t30 as usize as u64;
							t28[j] = t31 as u32;
							t28[8 + j] = (t31 >> 32) as u32;
						}
						t26 = core::mem::transmute::<[u32; 16], R<2>>(t28);
					} else {
						let t32 = i23fa898e87babca6(l, lid0, t24, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t26 = splat64(t32 as usize as u64);
					}
					t23 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], t23[r])));
				}
				if any(&t25) {
					let t33: R<2>;
					let t34 = bits(&t25);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 16];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t38: u64 = t37 as usize as u64;
							t35[j] = t38 as u32;
							t35[8 + j] = (t38 >> 32) as u32;
						}
						t33 = core::mem::transmute::<[u32; 16], R<2>>(t35);
					} else {
						let t39 = i23fa898e87babca6(l, lid0, t25, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t33 = splat64(t39 as usize as u64);
					}
					t23 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t33[r], t23[r])));
				}
				x16 = t23;
				let t40 = addrs_w(x16, live);
				let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t45 = splat(268435455u32);
				let t46: R<1> = R([vandq_u32(x13[0], t45[0])]);
				let t47 = ie071f504fc646695(l, lid0, live, arg0, x11, t41, t42, t43, t44, x12, x10, x15, 3u32, x16, t46);
			}
		}
	}
}

/// `wv_list`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18020c1d9e92c5db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `ukl_atomic_or`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180af0dfdd45ddc3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(8 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(8 * r), x1[r]); }
	for j in 0..8 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((x0b as *mut u8).add(t1[j] as usize * 1) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180ca8d5ab5706b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = i53f67c9294f978b8(l, lid0, t0, x1b, x1i, x2, t5);
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t9[8 + j] as u64) << 32 | t9[j] as u64, (t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			let t15 = splat64(0u64);
			t7 = i9746db4fcee249a6(l, lid0, t0, t15, 0u32, x3, t6);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x3[r])));
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t18 = splat64(0u64);
	let t19 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t18, 0u32, x3, t19);
	x5 = i7c3f3de696de4968(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t20: R<1> = R([x3[0]]);
	let t21 = splat(x6);
	x7 = R([vandq_u32(t20[0], t21[0])]);
	let mut t22 = live;
	loop {
		let t23 = splat(if true { u32::MAX } else { 0 });
		t22 = R([vandq_u32(t22[0], t23[0])]);
		if !any(&t22) { break; }
		let t24: R<1>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t26[j] as usize).wrapping_mul(4)));
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
		} else {
			let t30: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t31: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t32 = cat_w(t30, t31);
			let t33 = splat64(x5 as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			t24 = i37864869d0862691(l, lid0, t22, t34);
		}
		x8 = t24;
		let t35 = Z1;
		let t36: R<1> = R([vceqq_u32(x8[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(t22[0], t36[0])]);
		{
			let t38 = splat(0i32 as u32);
			res = R([vbslq_u32(t37[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t37[0])]);
		}
		let t39: R<1> = R([vandq_u32(t22[0], live[0])]);
		if any(&t39) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t40 = t39;
			loop {
				let t41 = ix_on(t40, x1i);
				let t42 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t41, 80);
				let t43 = splat(x10);
				let t44: R<1> = R([vcltq_u32(t43[0], t42[0])]);
				let t45: R<1> = R([vandq_u32(t44[0], x9[0])]);
				t40 = R([vandq_u32(t40[0], t45[0])]);
				if !any(&t40) { break; }
				let t46 = splat(1u32);
				let t47: R<1> = R([vsubq_u32(x8[0], t46[0])]);
				let t48: R<2>;
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let mut t51 = [0u32; 16];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a0, t50[j], x10);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					let t55 = splat64(a0 as usize as u64);
					let t56 = splat(x10);
					t48 = ida10d64194e4ab8c(l, lid0, t40, t55, t47, t56);
				}
				let t57 = splat(x10);
				let t58 = i53f67c9294f978b8(l, lid0, t40, x1b, x1i, x2, t57);
				let t59 = eq64(t48, t58);
				x9 = R([vbslq_u32(t40[0], t59[0], x9[0])]);
				let t60: R<1> = R([vandq_u32(t40[0], live[0])]);
				let t61 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t62: R<1> = R([vandq_u32(t39[0], x9[0])]);
			if any(&t62) {
				let t63: R<1>;
				let t64 = bits(&t62);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t66 = [0u32; 8];
					let mut t67 = t64;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), a0, t65[j]);
						t66[j] = t68 as u32;
					}
					t63 = core::mem::transmute::<[u32; 8], R<1>>(t66);
				} else {
					let t69 = splat64(a0 as usize as u64);
					t63 = icf1759c879d72208(l, lid0, t62, t69, x7);
				}
				res = R([vbslq_u32(t62[0], t63[0], res[0])]);
				live = R([vbicq_u32(live[0], t62[0])]);
			}
		}
		let t70: R<1> = R([vandq_u32(t22[0], live[0])]);
		let t71 = splat(1u32);
		let t72: R<1> = R([vaddq_u32(x7[0], t71[0])]);
		let t73 = splat(x6);
		x7 = R([vandq_u32(t72[0], t73[0])]);
		t22 = R([vandq_u32(t22[0], live[0])]);
	}
	res
}

/// `chains_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18285be5f5782f2f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t12 = cat_w(lo(t11), Z1);
		let t13 = i33e515bd44c9eac0(l, lid0, live, arg5, 10u32, t12);
		let t14: R<1> = R([vmvnq_u32(t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = ib596f4aa5a019139(l, lid0, live, arg0, arg2);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i81f586590b5c0ebc(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `consolidate_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i187f4dff89ab891d(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `replace_rows_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18b31b0c3312cd5e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			iab393d33c61eec29(l, lid0, live, t11, t13);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18bd3816eefd2f18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18d8f2bfb8cb20db(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i959539b1a11f39df(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i959539b1a11f39df(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `consolidate_ranks_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18fda4e26cfc39a2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i52bef7f27a93e5d6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i52bef7f27a93e5d6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i190e9ae4ce8c7bf1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = id5fca817e27ac488(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ibda2be0d5585d43e(l, lid0, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t9 = i8912502233fac193(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	{
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x7[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1949ce74b563d1ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19643f5bde274112(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i4e99dd696fd2ddd3(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i4e99dd696fd2ddd3(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = lt64s(x4, x5);
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `bloom_x`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i199f8be04ef62f9a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5: R<1>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = ib506404988dba191(l, lid0, t0, x0, x2);
		}
		let t11 = splat(16u32);
		let t12: R<1> = R([vceqq_u32(t5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = R([vaddq_u32(x1[0], t13[0])]);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			t14 = R([vbslq_u32(t13[0], t17[0], t14[0])]);
		}
		let t18: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t19 = splat(x2);
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t21 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_commit_commit_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19a93a9be5460207(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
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
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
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
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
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

/// `src_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19ec44f86206fddd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19f055e2d0d50a2b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = i9363505b8ca6b5ab(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i3fc027e268e943d9(l, lid0, live, x0, t4);
	x4 = i9363505b8ca6b5ab(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = ia79ce7418f96440c(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = ia79ce7418f96440c(l, lid0, live, t14, x1);
	let t17: R<1> = R([x6[0]]);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<1> = R([x6[0]]);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<1> = R([x6[0]]);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `state_layers`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a47a14b5a70c5b7(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = x1;
	loop {
		let mut t0: bool = x4 != 4294967295u32;
		if t0 {
			t0 = x3 < 65u32;
		}
		if !t0 { break; }
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
		let t2 = iccf92246b536d40a(l, lid0, splat(u32::MAX), arg0, x4);
		if true { core::ptr::copy(t2.as_ptr(), x2.wrapping_add((t1 as u64).wrapping_mul(80u64) as usize) as *mut u8, 80); }
		x4 = (x2.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(80u64) as usize).wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x3;
	return res;
}

