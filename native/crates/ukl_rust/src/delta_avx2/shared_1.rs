//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00ebfe2efd1583b5(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<1> = R([vbslq_u32(live[0], x1[0], Z)]);
	let t1 = vmaxvq_u32(t0[0]);
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0109f31bcaeaaed1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<1>; 16], x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = ifbf29e6a87ce9f48(l, lid0, live, arg5, x2, x7, 64u32);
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
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		i9c3098a79334c569(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		let t34: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
		let t37 = splat(6u32);
		i6a6172a756aa72c7(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_tg_exclusive_sum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i018b428c2fa13817(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg29: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z1;
		let t0 = iota(x4);
		x9 = if7de10d30ee36032(l, lid0, live, x0, t0, &mut x8);
		x7_0 = R([vsubq_u32(x9[0], x0[0])]);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 8];
		let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x7_0);
		let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x7_4);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = idcc264b50ac979e0(l, lid0, live, x0, t4);
	let t5 = splat(7u32);
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg29.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x10)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	if ((x6) <= (8u32)) {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t12) {
			let mut t14: R<1>;
			if all(&t12) {
				let t15 = (arg29 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg29 as *const u32;
				let mut t18 = Z1;
				let t19 = words1(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t20 = Z1;
			t11 = R([vbslq_u32(t13[0], t20[0], t11[0])]);
		}
		x11 = t11;
		x12 = idcc264b50ac979e0(l, lid0, live, x11, t4);
		let t21: R<1> = R([vsubq_u32(x12[0], x11[0])]);
		let t22 = splat(x5);
		let t23 = idb2b372f05ad580c(l, lid0, live, t21, t22);
		let t24: R<1> = R([vaddq_u32(t23[0], x10[0])]);
		x7_0 = R([vsubq_u32(t24[0], x0[0])]);
		x7_4 = idb2b372f05ad580c(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg29.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg29.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg29.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		let t30 = splat((arg29.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], x10[0])]);
		x7_0 = R([vsubq_u32(t31[0], x0[0])]);
		x7_4 = splat((arg29.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i20df2760bcb5ce2d(l, lid0, live);
	let mut t32 = [[0u8; 8]; 8];
	let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x7_0);
	let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x7_4);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01ae0559e62d0295(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_204;
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01c8bcdbaa983924(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib7c24f594b631e17(l, lid0, live, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<1>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				t5 = i6530994c99f3902c(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				ia24cedc4624d8b5a(l, lid0, live, x0);
			}
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				t17 = i6530994c99f3902c(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			{
				let t27 = words1(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words1(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31: R<1> = R([vbicq_u32(live[0], t25[0])]);
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[8 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words1(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_t_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i021962cfc8765814(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vcgeq_u32(x0[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(!0u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6: R<1> = R([vmulq_u32(x0[0], t0[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `parts_seal`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i021c474a22e7cda1(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<1>, x2: u32, x3: u32, arg29: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z1; 10];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = i7e0707f7968a4a86(l, lid0, splat(u32::MAX), x1, x2, arg29);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = bits(&t2);
		if t3.count_ones() <= 2 {
			let mut t4 = t3;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t6[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t7 = words1(x5);
				t7[j] = x5_j as u32;
				x5 = regs1(t7);
			}
			break;
		}
		let t8: R<1> = R([vcltq_u32(x5[0], x1[0])]);
		t2 = R([vandq_u32(t2[0], t8[0])]);
		if !any(&t2) { break; }
		let t9: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((1u32 & 31) as i32))]);
		x5 = R([vbslq_u32(t2[0], t9[0], x5[0])]);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12: R<1> = R([vcleq_u32(t11[0], x5[0])]);
		t10 = R([vandq_u32(t10[0], t12[0])]);
		if !any(&t10) { break; }
		let mut t13 = Z1;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = R([vbslq_u32(t10[0], t15[0], x8[0])]);
			let mut t16 = t10;
			loop {
				let t17: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-1))]);
				let t18: R<1> = R([vcltq_u32(x8[0], t17[0])]);
				t16 = R([vandq_u32(t16[0], t18[0])]);
				if !any(&t16) { break; }
				let mut t19 = Z1;
				let t20 = splat(x7);
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(8 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t23x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(8 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0))]);
				let t24: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26: R<1> = R([vmulq_u32(x9[0], t25[0])]);
					t24 = R([vaddq_u32(t26[0], x10[0])]);
				} else {
					let t27 = splat(2u32);
					let t28: R<1> = R([vmulq_u32(x9[0], t27[0])]);
					let t29 = splat(x7);
					let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
					t24 = R([vaddq_u32(t30[0], x10[0])]);
				}
				x11 = t24;
				let t31: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33: R<1> = R([vmulq_u32(x9[0], t32[0])]);
					let t34 = splat(x6);
					let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
					let t36: R<1> = R([vsubq_u32(t35[0], t1[0])]);
					t31 = R([vsubq_u32(t36[0], x10[0])]);
				} else {
					let t37 = splat(x7);
					t31 = R([vaddq_u32(x11[0], t37[0])]);
				}
				x12 = t31;
				let t38: R<1> = R([vcgeq_u32(x12[0], x1[0])]);
				let t39: R<1> = R([vandq_u32(t16[0], t38[0])]);
				if any(&t39) {
					t19 = R([vorrq_u32(t19[0], t39[0])]);
				}
				let t40: R<1> = R([vbicq_u32(vandq_u32(t16[0], live[0]), t19[0])]);
				if any(&t40) {
					let t41 = splat(8u32);
					let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
					let t43 = splat(336u32);
					let t44: R<1> = R([vaddq_u32(t43[0], t42[0])]);
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46: R<1> = R([vmulq_u32(t41[0], x12[0])]);
					let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50: R<1> = R([vandq_u32(t40[0], t49[0])]);
					{
						let t51: R<1> = R([vmulq_u32(t41[0], x11[0])]);
						let t52: R<1> = R([vaddq_u32(t43[0], t51[0])]);
						let t53 = words1(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54: R<1> = R([vmulq_u32(t41[0], x12[0])]);
						let t55: R<1> = R([vaddq_u32(t43[0], t54[0])]);
						let t56 = words1(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t58 = splat(x3);
				let t59: R<1> = R([vaddq_u32(x8[0], t58[0])]);
				x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
			}
			i1524a186ede64168(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60: R<1> = R([vandq_u32(t10[0], live[0])]);
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z1;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64: R<1> = R([vcltq_u32(t63[0], x1[0])]);
		t62 = R([vandq_u32(t62[0], t64[0])]);
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let mut t67 = Z2;
		let t68: R<1> = R([vandq_u32(t62[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t62[0], t66[0])]);
		if any(&t68) {
			let t70: R<2>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				t70 = R([t72.0, t72.1]);
			} else {
				let mut t73 = Z2;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t74 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t75 = (8u32 as usize) * 1;
					t73 = ldj_u64(|j| t74.add(j * t75) as *const u8);
				} else {
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t77 = ix_on(t68, t76);
					t73 = ld_u64(x0 as *const u8, t77, 1);
				}
				t70 = t73;
			}
			t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t70[r], t67[r])));
		}
		{
			let t78 = splat64(0i64 as u64);
			t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t78[r], t67[r])));
		}
		x18 = t67;
		let t79: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let t80: R<2>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t81 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t82 = vld2q_u32((t81 as *const u32).add(0));
			t80 = R([t82.0, t82.1]);
		} else {
			let mut t83 = Z2;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t84 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t85 = (8u32 as usize) * 1;
				t83 = ldj_u64(|j| t84.add(j * t85) as *const u8);
			} else {
				let t86: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t87 = ix_on(t62, t86);
				t83 = ld_u64(x0 as *const u8, t87, 1);
			}
			t80 = t83;
		}
		let t88 = ne64(t80, x18);
		let t89: R<1> = R([vceqq_u32(t65[0], t61[0])]);
		let t90: R<1> = R([vorrq_u32(t89[0], t88[0])]);
		x19 = R([vandq_u32(t79[0], t90[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vandq_u32(t62[0], x19[0])]);
		let t93: R<1> = R([vbicq_u32(t62[0], x19[0])]);
		{
			t91 = R([vbslq_u32(t92[0], t1[0], t91[0])]);
		}
		{
			t91 = R([vbslq_u32(t93[0], t61[0], t91[0])]);
		}
		let t94 = i018b428c2fa13817(l, lid0, t62, t91, x2, x3, arg29);
		let t95 = iota(0u32);
		let t96 = ix_on(t62, t95);
		x20_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t96, 8);
		let t97 = ix_on(t62, t95);
		x20_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t97, 8);
		i1524a186ede64168(l, lid0, t62);
		let t98: R<1> = R([vandq_u32(t62[0], x19[0])]);
		{
			let t99: R<1> = R([vaddq_u32(x15[0], x20_0[0])]);
			let t100 = splat(8u32);
			let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
			let t102 = splat(336u32);
			let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
			let t104 = words1(t103);
			stj_u64(t98, x18, |j| (x0 as *mut u8).add(t104[j] as usize * 1));
		}
		let t105: R<1> = R([vaddq_u32(x15[0], x20_4[0])]);
		x15 = R([vbslq_u32(t62[0], t105[0], x15[0])]);
		i1524a186ede64168(l, lid0, t62);
		let t106: R<1> = R([vandq_u32(t62[0], live[0])]);
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t107 = iota(x2);
		let t108: R<1> = R([vceqq_u32(t107[0], t61[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t110 = splat(8u32);
			let t111: R<1> = R([vmulq_u32(t110[0], x15[0])]);
			let t112 = splat(16u32);
			let t113: R<1> = R([vaddq_u32(t112[0], t111[0])]);
			let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t113);
			let t115 = bits(&t109);
			if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t114[j] as usize).wrapping_mul(1) as u64); }
			let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
			let t117 = bits(&t109);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `own_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02270f29ab0d2abd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>, x3: R<1>, x4b: *const u8, x4i: R<1>, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ix_on(t0, x4i);
		let t4 = ld_u32(x4b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 32);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, t7[j], t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			let t12 = splat(x1);
			t5 = i736eca888fd90e30(l, lid0, t0, x0, t12, x2, t4);
		}
		let t13 = ix_on(t0, x4i);
		let t14 = ld_u32(x4b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 32);
		let t15: R<2>;
		let t16 = bits(&t0);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t22 = splat(x1);
			t15 = i736eca888fd90e30(l, lid0, t0, x0, t22, x3, t14);
		}
		let t23 = ne64(t5, t15);
		let t24: R<1> = R([vandq_u32(t0[0], t23[0])]);
		{
			let t25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t24[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t27 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t28 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_sort_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i022d0d6d6177f97b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i7dc1d2130937781f(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i7dc1d2130937781f(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `clif_t_ld`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i026e828e67d22b49(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = i814a10425bec4c3e(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = iff8cac079a8055fb(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `merge_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02777b3ba8bc4caf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let [mut x34_16, mut x34_20] = [Z1; 2];
	let mut x34_0 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i9ae53731cf38373c(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i4bbbd254190fb5fd(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x34_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t22, 208);
		i5b03adb5d0db133d(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x34_0, 12u32, x34_0, x34_16, x34_20, t23, x32);
	}
}

/// `sk_cell`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02c133942fbd0384(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x1) < (32u32)) {
		t0 = x1;
	} else {
		t0 = 32u32;
	}
	res = x0.wrapping_mul(32u32).wrapping_add(t0).wrapping_sub(1u32);
	return res;
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03187ee1653ba373(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x40 = [0u8; 4160];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x37_0: u64 = 0;
	let mut x37_8: i64 = 0;
	let [mut x43, mut x46, mut x49, mut x50_0, mut x50_4] = [Z1; 5];
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_0 = (arg2 as *const u64).read_unaligned();
	x37_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x41 = i3d85760d62816137(l, lid0, t0.as_ptr(), x37_0 as u32, x40.as_mut_ptr() as *const u8);
	x42 = i2f8ba3661375c634(l, lid0, x38);
	let t16 = Z1;
	x43 = t16;
	x44 = x30;
	loop {
		let t17 = iota(x44);
		let t18 = splat(x42);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		if !all(&t19) { break; }
		let t20 = id58c46b49e6c4cec(l, lid0, splat(u32::MAX), x38, x44);
		let t21 = ic8f3ea8f6891619e(l, lid0, splat(u32::MAX), x40.as_mut_ptr() as *const u8, x41, t20, 0u64 as u64 as usize as *const u8, t16, 0i32);
		x43 = R([vaddq_u32(x43[0], t21[0])]);
		x44 = x44.wrapping_add(x31);
	}
	let mut t22 = live;
	loop {
		let t23 = iota(x44);
		let t24 = splat(x42);
		let t25: R<1> = R([vcltq_u32(t23[0], t24[0])]);
		t22 = R([vandq_u32(t22[0], t25[0])]);
		if !any(&t22) { break; }
		let t26: R<2>;
		let t27 = bits(&t22);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ic7474d6b40a5db1b(l, lid0, x38, x44.wrapping_add(j as u32));
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t26 = id58c46b49e6c4cec(l, lid0, t22, x38, x44);
		}
		let t32 = ic8f3ea8f6891619e(l, lid0, t22, x40.as_mut_ptr() as *const u8, x41, t26, 0u64 as u64 as usize as *const u8, t16, 0i32);
		let t33: R<1> = R([vaddq_u32(x43[0], t32[0])]);
		x43 = R([vbslq_u32(t22[0], t33[0], x43[0])]);
		let t34: R<1> = R([vandq_u32(t22[0], live[0])]);
		x44 = x44.wrapping_add(x31);
	}
	let t35 = iff7496fbc7e43228(l, lid0, splat(u32::MAX), x43, x30, x31, arg29);
	x43 = splat(t35);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t36 = iota(x30);
		let t37: R<1> = R([vceqq_u32(t36[0], t16[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39 = splat64(x39 as usize as u64);
			let t40 = i5e3ec8b09dba24e5(l, lid0, t38, t39, x43);
			let t41 = bits(&t38);
			if t41 != 0 {
			    let j = 31 - t41.leading_zeros() as usize;
			    (arg29_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t40)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x45 = (arg29_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x46 = t16;
	if ((x45) == (4294967295u32)) {
		return;
	}
	x47 = 0u32;
	loop {
		if !(x47 < x42) { break; }
		x48 = x30.wrapping_add(x47);
		let t42 = iota(x48);
		let t43 = splat(x42);
		let t44: R<1> = R([vcltq_u32(t42[0], t43[0])]);
		let mut t45 = Z1;
		let t46: R<1> = R([vmvnq_u32(t44[0])]);
		if any(&t44) {
			let t47: R<2>;
			let t48 = bits(&t44);
			if t48.count_ones() <= 2 {
				let mut t49 = [0u32; 16];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = ic7474d6b40a5db1b(l, lid0, x38, x48.wrapping_add(j as u32));
					let t52: u64 = t51 as u64;
					t49[j] = t52 as u32;
					t49[8 + j] = (t52 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 16], R<2>>(t49);
			} else {
				t47 = id58c46b49e6c4cec(l, lid0, t44, x38, x48);
			}
			let t53 = ic8f3ea8f6891619e(l, lid0, t44, x40.as_mut_ptr() as *const u8, x41, t47, 0u64 as u64 as usize as *const u8, t16, 0i32);
			t45 = R([vbslq_u32(t44[0], t53[0], t45[0])]);
		}
		{
			t45 = R([vbslq_u32(t46[0], t16[0], t45[0])]);
		}
		x49 = t45;
		let t54 = i018b428c2fa13817(l, lid0, splat(u32::MAX), x49, x30, x31, arg29);
		let t55 = iota(0u32);
		x50_0 = ld_u32((t54.as_ptr() as *const u8) as *const u8, t55, 8);
		x50_4 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(4) as *const u8, t55, 8);
		let t56: R<1> = R([vcneq_u32(x49[0], t16[0])]);
		if any(&t56) {
			let t57: R<2>;
			let t58 = bits(&t56);
			if t58.count_ones() <= 2 {
				let mut t59 = [0u32; 16];
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = ic7474d6b40a5db1b(l, lid0, x38, x48.wrapping_add(j as u32));
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t57 = core::mem::transmute::<[u32; 16], R<2>>(t59);
			} else {
				t57 = id58c46b49e6c4cec(l, lid0, t56, x38, x48);
			}
			let t63 = splat(x45);
			let t64: R<1> = R([vaddq_u32(t63[0], x46[0])]);
			let t65: R<1> = R([vaddq_u32(t64[0], x50_0[0])]);
			let t66 = ic8f3ea8f6891619e(l, lid0, t56, x40.as_mut_ptr() as *const u8, x41, t57, x39, t65, x37_8 as i32);
		}
		x46 = R([vaddq_u32(x46[0], x50_4[0])]);
		x47 = x47.wrapping_add(x31);
	}
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i038efe0b189c8eaa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03daf417bf2884ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: *const u8 = core::ptr::null();
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: bool = false;
	let mut x56: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x57, mut x58, mut x61, mut x62, mut x63, mut x64, mut x67, mut x70, mut x71, mut x72, mut x65_0, mut x66_0, mut x65_4, mut x66_4] = [Z1; 17];
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x37.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x42 = 0u32;
		't16: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t17 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x43);
		x45 = i6874341529fc457a(l, lid0, splat(u32::MAX), x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t18 = iota(x49);
			let t19 = splat(x44);
			let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
			let mut t21: R<1> = t20;
			if any(&t20) {
				let t22: R<2>;
				let t23 = bits(&t20);
				if t23.count_ones() <= 2 {
					let mut t24 = [0u32; 16];
					let mut t25 = t23;
					while t25 != 0 {
						let j = t25.trailing_zeros() as usize;
						t25 &= t25 - 1;
						let t26 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t27: u64 = t26 as u64;
						t24[j] = t27 as u32;
						t24[8 + j] = (t27 >> 32) as u32;
					}
					t22 = core::mem::transmute::<[u32; 16], R<2>>(t24);
				} else {
					t22 = iad27f547e8f12d89(l, lid0, t20, x43, t18);
				}
				let t28: R<1> = R([t22[0]]);
				let t29: R<1>;
				let t30 = bits(&t20);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t31[j]);
						t32[j] = t34;
					}
					t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					t29 = i6a103a4328dcae84(l, lid0, t20, x38, t28);
				}
				let t35 = splat(4294967295u32);
				let t36: R<1> = R([vceqq_u32(t29[0], t35[0])]);
				t21 = R([vbslq_u32(t20[0], t36[0], t21[0])]);
			}
			x50 = t21;
			let mut t37 = Z1;
			let t38: R<1> = R([vmvnq_u32(x50[0])]);
			{
				let t39 = splat(1u32);
				t37 = R([vbslq_u32(x50[0], t39[0], t37[0])]);
			}
			{
				let t40 = Z1;
				t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
			}
			let t41 = iff7496fbc7e43228(l, lid0, splat(u32::MAX), t37, x30, x31, arg29);
			x47 = x47.wrapping_add(t41);
			x48 = x48.wrapping_add(x31);
		}
		let t42 = splat(x47);
		x47 = i7e0707f7968a4a86(l, lid0, splat(u32::MAX), t42, x30, arg29);
		let t43 = Z1;
		x51 = t43;
		if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		} else {
			let t44 = iota(x30);
			let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			{
				let t47: R<1>;
				let t48 = bits(&t46);
				let mut t49 = [0u32; 8];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = if4a789fdf7d52a3e(l, lid0, x38, x47);
					t49[j] = t51;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t49);
				x51 = R([vbslq_u32(t46[0], t47[0], x51[0])]);
			}
		}
		x52 = i7e0707f7968a4a86(l, lid0, splat(u32::MAX), x51, x30, arg29);
		x53 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x38, x47);
		let t52 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x38);
		let t53: u32;
		if ((x53) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t53 = 0u32;
		}
		x54 = t53;
		let t54: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 12u32, t54);
		let t55: u32;
		if x55 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i4e6e939dfe4d1970(l, lid0, splat(u32::MAX), t56, x30, x31, arg29);
		let t58 = splat(t57);
		let t59 = i7e0707f7968a4a86(l, lid0, splat(u32::MAX), t58, x30, arg29);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			id8bbda7a653c0f6c(l, lid0, splat(u32::MAX), x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t43;
		x58 = t43;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t43;
			let t60 = splat(4294967295u32);
			x62 = t60;
			x63 = t43;
			if (((x60) as u64 + 7) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 7) < ((x44) as u64) {
				let t61 = iota(x60);
				let t62 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x43, t61);
				x61 = R([t62[0]]);
				x62 = i6a103a4328dcae84(l, lid0, splat(u32::MAX), x38, x61);
				let t63: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t64 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t63 = R(core::array::from_fn(|r| vld1q_u32((t64 as *const u32).add(8 * r))));
				} else {
					let mut t65 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t66 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t67 = (4u32 as usize) * 1;
						t65 = ldj_u32(|j| t66.add(j * t67) as *const u8);
					} else {
						let t68: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t65 = ld_u32(x37 as *const u8, t68, 1);
					}
					t63 = t65;
				}
				x63 = t63;
			} else {
				let t69 = iota(x60);
				let t70 = splat(x44);
				let t71: R<1> = R([vcltq_u32(t69[0], t70[0])]);
				let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
				if any(&t72) {
					let t73: R<2>;
					let t74 = bits(&t72);
					if t74.count_ones() <= 2 {
						let mut t75 = [0u32; 16];
						let mut t76 = t74;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t73 = core::mem::transmute::<[u32; 16], R<2>>(t75);
					} else {
						t73 = iad27f547e8f12d89(l, lid0, t72, x43, t69);
					}
					let t79: R<1> = R([t73[0]]);
					x61 = R([vbslq_u32(t72[0], t79[0], x61[0])]);
					let t80: R<1>;
					let t81 = bits(&t72);
					if t81.count_ones() <= 2 {
						let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x61);
						let mut t83 = [0u32; 8];
						let mut t84 = t81;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t82[j]);
							t83[j] = t85;
						}
						t80 = core::mem::transmute::<[u32; 8], R<1>>(t83);
					} else {
						t80 = i6a103a4328dcae84(l, lid0, t72, x38, x61);
					}
					x62 = R([vbslq_u32(t72[0], t80[0], x62[0])]);
					let t86: R<1>;
					if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
						let t87 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t86 = R(core::array::from_fn(|r| vld1q_u32((t87 as *const u32).add(8 * r))));
					} else {
						let mut t88 = Z1;
						if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
							let t89 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t90 = (4u32 as usize) * 1;
							t88 = ldj_u32(|j| t89.add(j * t90) as *const u8);
						} else {
							let t91: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t92 = ix_on(t72, t91);
							t88 = ld_u32(x37 as *const u8, t92, 1);
						}
						t86 = t88;
					}
					x63 = R([vbslq_u32(t72[0], t86[0], x63[0])]);
				}
			}
			let t93: R<1> = R([vceqq_u32(x62[0], t60[0])]);
			let t94 = iota(x60);
			let t95 = splat(x44);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			x64 = R([vandq_u32(t96[0], t93[0])]);
			let mut t97 = Z1;
			let t98: R<1> = R([vmvnq_u32(x64[0])]);
			{
				let t99 = splat(1u32);
				t97 = R([vbslq_u32(x64[0], t99[0], t97[0])]);
			}
			{
				t97 = R([vbslq_u32(t98[0], t43[0], t97[0])]);
			}
			let t100 = i018b428c2fa13817(l, lid0, splat(u32::MAX), t97, x30, x31, arg29);
			let t101 = iota(0u32);
			x65_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 8);
			x65_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t102 = i018b428c2fa13817(l, lid0, splat(u32::MAX), x63, x30, x31, arg29);
			x66_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t101, 8);
			x66_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t103 = splat(x52);
			let t104: R<1> = R([vcltq_u32(x58[0], t103[0])]);
			let mut t105 = Z1;
			let t106: R<1> = R([vmvnq_u32(t104[0])]);
			{
				let t107 = splat(x52);
				let t108: R<1> = R([vsubq_u32(t107[0], x58[0])]);
				let t109: R<1> = R([vcltq_u32(t108[0], x65_4[0])]);
				let mut t110 = Z1;
				let t111: R<1> = R([vandq_u32(t104[0], t109[0])]);
				let t112: R<1> = R([vbicq_u32(t104[0], t109[0])]);
				{
					let t113 = splat(x52);
					let t114: R<1> = R([vsubq_u32(t113[0], x58[0])]);
					t110 = R([vbslq_u32(t111[0], t114[0], t110[0])]);
				}
				{
					t110 = R([vbslq_u32(t112[0], x65_4[0], t110[0])]);
				}
				t105 = R([vbslq_u32(t104[0], t110[0], t105[0])]);
			}
			{
				t105 = R([vbslq_u32(t106[0], t43[0], t105[0])]);
			}
			x67 = t105;
			if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
			} else {
				let t115 = iota(x30);
				let t116: R<1> = R([vceqq_u32(t115[0], t43[0])]);
				let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
				{
					x68 = 0u32;
					let mut t118 = t117;
					loop {
						let t119 = splat(x68);
						let t120: R<1> = R([vcltq_u32(t119[0], x67[0])]);
						t118 = R([vandq_u32(t118[0], t120[0])]);
						if !any(&t118) { break; }
						x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t118) { (arg29_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
						if any(&t118) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t121: R<1> = R([vandq_u32(t118[0], live[0])]);
						let t122 = x68;
						x68 = x68.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x60) as u64 + 7) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 7) < ((x44) as u64) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t123: R<1> = R([vcneq_u32(x62[0], t60[0])]);
				let mut t124 = Z1;
				let t125: R<1> = R([vmvnq_u32(t123[0])]);
				{
					t124 = R([vbslq_u32(t123[0], x62[0], t124[0])]);
				}
				if any(&t125) {
					let t126 = splat(x52);
					let t127: R<1> = R([vcltq_u32(x70[0], t126[0])]);
					let mut t128 = Z1;
					let t129: R<1> = R([vandq_u32(t125[0], t127[0])]);
					let t130: R<1> = R([vbicq_u32(t125[0], t127[0])]);
					if any(&t129) {
						let t131 = splat(1u32);
						let t132: R<1> = R([vaddq_u32(t131[0], x65_0[0])]);
						let t133 = ix_on(t129, t132);
						let t134 = arg29_x28 as *const u32;
						let mut t135 = Z1;
						let t136 = words1(t133);
						t135 = ldj_u32(|j| t134.add(t136[j] as usize) as *const u8);
						t128 = R([vbslq_u32(t129[0], t135[0], t128[0])]);
					}
					{
						let t137 = splat(x52);
						let t138: R<1> = R([vsubq_u32(x70[0], t137[0])]);
						let t139 = splat(x46);
						let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
						let t141 = splat(x56);
						let t142: R<1> = R([vaddq_u32(t141[0], t140[0])]);
						t128 = R([vbslq_u32(t130[0], t142[0], t128[0])]);
					}
					t124 = R([vbslq_u32(t125[0], t128[0], t124[0])]);
				}
				x71 = t124;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t143 = splat(4u32);
				let t144: R<1> = R([vaddq_u32(x71[0], t143[0])]);
				let t145 = words1(t144);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t145[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t146 = splat(0u16 as u32);
					let t147 = words1(x71);
					stjf_u16(t146, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t147[j] as usize * 1));
					let t148 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t149 = splat(24u32);
				let t150: R<1> = R([vaddq_u32(x71[0], t149[0])]);
				let t151 = splat(8u32);
				let t152 = words1(t150);
				stjf_u32(t151, |j| (x38 as *mut u8).add(t152[j] as usize * 1));
				let t153 = splat(28u32);
				let t154: R<1> = R([vaddq_u32(x71[0], t153[0])]);
				let t155 = words1(t154);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t155[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t156: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t157 = i5fdf03a2f2800d07(l, lid0, splat(u32::MAX), x37, x44, x45, t156, x74);
					let t158 = i5fdf03a2f2800d07(l, lid0, splat(u32::MAX), x37, x44, x45, x72, x74);
					let t159: R<1> = R([vsubq_u32(t157[0], t158[0])]);
					let t160 = splat(32u32);
					let t161: R<1> = R([vaddq_u32(x71[0], t160[0])]);
					let t162 = splat(4u32.wrapping_mul(x74));
					let t163: R<1> = R([vaddq_u32(t161[0], t162[0])]);
					let t164 = words1(t163);
					stjf_u32(t159, |j| (x38 as *mut u8).add(t164[j] as usize * 1));
					let t165 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t166 = words1(x71);
				stjf_u32(x61, |j| (x38 as *mut u8).add(t166[j] as usize * 1));
				if any(&x64) {
					ie8f8128b357cb2d3(l, lid0, x64, x38, x71);
				}
			} else {
				let t167 = splat(x44);
				let t168: R<1> = R([vcltq_u32(t94[0], t167[0])]);
				let t169: R<1> = R([vandq_u32(live[0], t168[0])]);
				if any(&t169) {
					x70 = R([vaddq_u32(x58[0], x65_0[0])]);
					let t170: R<1> = R([vcneq_u32(x62[0], t60[0])]);
					let mut t171 = Z1;
					let t172: R<1> = R([vandq_u32(t169[0], t170[0])]);
					let t173: R<1> = R([vbicq_u32(t169[0], t170[0])]);
					{
						t171 = R([vbslq_u32(t172[0], x62[0], t171[0])]);
					}
					if any(&t173) {
						let t174 = splat(x52);
						let t175: R<1> = R([vcltq_u32(x70[0], t174[0])]);
						let mut t176 = Z1;
						let t177: R<1> = R([vandq_u32(t173[0], t175[0])]);
						let t178: R<1> = R([vbicq_u32(t173[0], t175[0])]);
						if any(&t177) {
							let t179 = splat(1u32);
							let t180: R<1> = R([vaddq_u32(t179[0], x65_0[0])]);
							let t181 = ix_on(t177, t180);
							let t182 = arg29_x28 as *const u32;
							let mut t183 = Z1;
							let t184 = words1(t181);
							t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
							t176 = R([vbslq_u32(t177[0], t183[0], t176[0])]);
						}
						{
							let t185 = splat(x52);
							let t186: R<1> = R([vsubq_u32(x70[0], t185[0])]);
							let t187 = splat(x46);
							let t188: R<1> = R([vmulq_u32(t186[0], t187[0])]);
							let t189 = splat(x56);
							let t190: R<1> = R([vaddq_u32(t189[0], t188[0])]);
							t176 = R([vbslq_u32(t178[0], t190[0], t176[0])]);
						}
						t171 = R([vbslq_u32(t173[0], t176[0], t171[0])]);
					}
					x71 = t171;
					x72 = R([vaddq_u32(x57[0], x66_0[0])]);
					let t191 = splat(4u32);
					let t192: R<1> = R([vaddq_u32(x71[0], t191[0])]);
					let t193 = words1(t192);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t193[j] as usize * 1));
					x73 = 0u32;
					loop {
						if !(x73 < 4u32) { break; }
						let t194 = splat(0u16 as u32);
						let t195 = words1(x71);
						stj_u16(t169, t194, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t195[j] as usize * 1));
						let t196 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t197 = splat(24u32);
					let t198: R<1> = R([vaddq_u32(x71[0], t197[0])]);
					let t199 = splat(8u32);
					let t200 = words1(t198);
					stj_u32(t169, t199, |j| (x38 as *mut u8).add(t200[j] as usize * 1));
					let t201 = splat(28u32);
					let t202: R<1> = R([vaddq_u32(x71[0], t201[0])]);
					let t203 = words1(t202);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t203[j] as usize * 1));
					x74 = 0u32;
					loop {
						if !(x74 < 8u32) { break; }
						let t204: R<1> = R([vaddq_u32(x72[0], x63[0])]);
						let t205: R<1>;
						let t206 = bits(&t169);
						if t206.count_ones() <= 2 {
							let t207 = core::mem::transmute::<R<1>, [u32; 8]>(t204);
							let mut t208 = [0u32; 8];
							let mut t209 = t206;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t207[j], x74);
								t208[j] = t210;
							}
							t205 = core::mem::transmute::<[u32; 8], R<1>>(t208);
						} else {
							t205 = i5fdf03a2f2800d07(l, lid0, t169, x37, x44, x45, t204, x74);
						}
						let t211: R<1>;
						let t212 = bits(&t169);
						if t212.count_ones() <= 2 {
							let t213 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
							let mut t214 = [0u32; 8];
							let mut t215 = t212;
							while t215 != 0 {
								let j = t215.trailing_zeros() as usize;
								t215 &= t215 - 1;
								let t216 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t213[j], x74);
								t214[j] = t216;
							}
							t211 = core::mem::transmute::<[u32; 8], R<1>>(t214);
						} else {
							t211 = i5fdf03a2f2800d07(l, lid0, t169, x37, x44, x45, x72, x74);
						}
						let t217: R<1> = R([vsubq_u32(t205[0], t211[0])]);
						let t218 = splat(32u32);
						let t219: R<1> = R([vaddq_u32(x71[0], t218[0])]);
						let t220 = splat(4u32.wrapping_mul(x74));
						let t221: R<1> = R([vaddq_u32(t219[0], t220[0])]);
						let t222 = words1(t221);
						stj_u32(t169, t217, |j| (x38 as *mut u8).add(t222[j] as usize * 1));
						let t223 = x74;
						x74 = x74.wrapping_add(1u32);
					}
					let t224 = words1(x71);
					stj_u32(t169, x61, |j| (x38 as *mut u8).add(t224[j] as usize * 1));
					let t225: R<1> = R([vandq_u32(t169[0], x64[0])]);
					if any(&t225) {
						ie8f8128b357cb2d3(l, lid0, t225, x38, x71);
					}
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x59 = x59.wrapping_add(x31);
		}
		if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		} else {
			let t226 = iota(x30);
			let t227: R<1> = R([vceqq_u32(t226[0], t43[0])]);
			let t228: R<1> = R([vandq_u32(live[0], t227[0])]);
			{
				if any(&t228) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
				if ((x47) > (x52)) {
					if any(&t228) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t229 = iota(x30);
		let t230 = Z1;
		let t231: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t232: R<1> = R([vandq_u32(live[0], t231[0])]);
		if any(&t232) {
			x40 = 0u32;
			let mut t233 = t232;
			loop {
				let t234: R<1>;
				let t235 = bits(&t233);
				let mut t236 = [0u32; 8];
				let mut t237 = t235;
				while t237 != 0 {
					let j = t237.trailing_zeros() as usize;
					t237 &= t237 - 1;
					let t238 = i2f8ba3661375c634(l, lid0, x39);
					t236[j] = t238;
				}
				t234 = core::mem::transmute::<[u32; 8], R<1>>(t236);
				let t239 = splat(x40);
				let t240: R<1> = R([vcltq_u32(t239[0], t234[0])]);
				t233 = R([vandq_u32(t233[0], t240[0])]);
				if !any(&t233) { break; }
				let mut t241 = Z1;
				let t242: R<2>;
				let t243 = bits(&t233);
				let mut t244 = [0u32; 16];
				let mut t245 = t243;
				while t245 != 0 {
					let j = t245.trailing_zeros() as usize;
					t245 &= t245 - 1;
					let t246 = ic7474d6b40a5db1b(l, lid0, x39, x40);
					let t247: u64 = t246 as u64;
					t244[j] = t247 as u32;
					t244[8 + j] = (t247 >> 32) as u32;
				}
				t242 = core::mem::transmute::<[u32; 16], R<2>>(t244);
				let t248: R<1> = R([t242[0]]);
				let t249: R<1>;
				let t250 = bits(&t233);
				let t251 = core::mem::transmute::<R<1>, [u32; 8]>(t248);
				let mut t252 = [0u32; 8];
				let mut t253 = t250;
				while t253 != 0 {
					let j = t253.trailing_zeros() as usize;
					t253 &= t253 - 1;
					let t254 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x38, t251[j]);
					t252[j] = t254;
				}
				t249 = core::mem::transmute::<[u32; 8], R<1>>(t252);
				x41 = t249;
				let t255 = splat(4294967295u32);
				let t256: R<1> = R([vceqq_u32(x41[0], t255[0])]);
				let t257: R<1> = R([vandq_u32(t233[0], t256[0])]);
				if any(&t257) {
					t241 = R([vorrq_u32(t241[0], t257[0])]);
				}
				let t258: R<1> = R([vbicq_u32(vandq_u32(t233[0], live[0]), t241[0])]);
				if any(&t258) {
					let t259 = words1(x41);
					stj_u32(t258, t255, |j| (x38 as *mut u8).add(t259[j] as usize * 1));
					let t260 = splat(8u32);
					let t261: R<1> = R([vaddq_u32(x41[0], t260[0])]);
					let t262 = splat((x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t263 = words1(t261);
					stj_u32(t258, t262, |j| (x38 as *mut u8).add(t263[j] as usize * 1));
					let t264 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
					let t265 = bits(&t258);
					if t265 != 0 { let j = 31 - t265.leading_zeros() as usize; (x38.wrapping_add(376usize) as *mut u64).write_unaligned((t264[j] as usize).wrapping_mul(1) as u64); }
				}
				let t266: R<1> = R([vandq_u32(t233[0], live[0])]);
				let t267 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x42 = 0u32;
		't268: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t269 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, live, t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, live, x43);
		x45 = i6874341529fc457a(l, lid0, live, x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t270 = iota(x49);
			let t271 = splat(x44);
			let t272: R<1> = R([vcltq_u32(t270[0], t271[0])]);
			let t273: R<1> = R([vandq_u32(live[0], t272[0])]);
			let mut t274: R<1> = t272;
			if any(&t273) {
				let t275: R<2>;
				let t276 = bits(&t273);
				if t276.count_ones() <= 2 {
					let mut t277 = [0u32; 16];
					let mut t278 = t276;
					while t278 != 0 {
						let j = t278.trailing_zeros() as usize;
						t278 &= t278 - 1;
						let t279 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t280: u64 = t279 as u64;
						t277[j] = t280 as u32;
						t277[8 + j] = (t280 >> 32) as u32;
					}
					t275 = core::mem::transmute::<[u32; 16], R<2>>(t277);
				} else {
					t275 = iad27f547e8f12d89(l, lid0, t273, x43, t270);
				}
				let t281: R<1> = R([t275[0]]);
				let t282: R<1>;
				let t283 = bits(&t273);
				if t283.count_ones() <= 2 {
					let t284 = core::mem::transmute::<R<1>, [u32; 8]>(t281);
					let mut t285 = [0u32; 8];
					let mut t286 = t283;
					while t286 != 0 {
						let j = t286.trailing_zeros() as usize;
						t286 &= t286 - 1;
						let t287 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t284[j]);
						t285[j] = t287;
					}
					t282 = core::mem::transmute::<[u32; 8], R<1>>(t285);
				} else {
					t282 = i6a103a4328dcae84(l, lid0, t273, x38, t281);
				}
				let t288 = splat(4294967295u32);
				let t289: R<1> = R([vceqq_u32(t282[0], t288[0])]);
				t274 = R([vbslq_u32(t273[0], t289[0], t274[0])]);
			}
			x50 = t274;
			let mut t290 = Z1;
			let t291: R<1> = R([vandq_u32(live[0], x50[0])]);
			let t292: R<1> = R([vbicq_u32(live[0], x50[0])]);
			{
				let t293 = splat(1u32);
				t290 = R([vbslq_u32(t291[0], t293[0], t290[0])]);
			}
			{
				t290 = R([vbslq_u32(t292[0], t230[0], t290[0])]);
			}
			let t294 = iff7496fbc7e43228(l, lid0, live, t290, x30, x31, arg29);
			x47 = x47.wrapping_add(t294);
			x48 = x48.wrapping_add(x31);
		}
		let t295 = splat(x47);
		x47 = i7e0707f7968a4a86(l, lid0, live, t295, x30, arg29);
		x51 = t230;
		let t296: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t297: R<1> = R([vandq_u32(live[0], t296[0])]);
		{
			let t298: R<1>;
			let t299 = bits(&t297);
			let mut t300 = [0u32; 8];
			let mut t301 = t299;
			while t301 != 0 {
				let j = t301.trailing_zeros() as usize;
				t301 &= t301 - 1;
				let t302 = if4a789fdf7d52a3e(l, lid0, x38, x47);
				t300[j] = t302;
			}
			t298 = core::mem::transmute::<[u32; 8], R<1>>(t300);
			x51 = R([vbslq_u32(t297[0], t298[0], x51[0])]);
		}
		x52 = i7e0707f7968a4a86(l, lid0, live, x51, x30, arg29);
		x53 = i882a268fddb8d7ab(l, lid0, live, x38, x47);
		let t303 = icdebbcf750390b4c(l, lid0, live, x38);
		let t304: u32;
		if ((x53) != (t303)) {
			t304 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t304 = 0u32;
		}
		x54 = t304;
		let t305: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = ia847df80af381a4b(l, lid0, live, arg5, 12u32, t305);
		let t306: u32;
		if x55 {
			t306 = 1u32;
		} else {
			t306 = 0u32;
		}
		let t307 = splat(t306);
		let t308 = i4e6e939dfe4d1970(l, lid0, live, t307, x30, x31, arg29);
		let t309 = splat(t308);
		let t310 = i7e0707f7968a4a86(l, lid0, live, t309, x30, arg29);
		if ((t310) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			id8bbda7a653c0f6c(l, lid0, live, x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t230;
		x58 = t230;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t230;
			let t311 = splat(4294967295u32);
			x62 = t311;
			x63 = t230;
			let t312 = iota(x60);
			let t313 = splat(x44);
			let t314: R<1> = R([vcltq_u32(t312[0], t313[0])]);
			let t315: R<1> = R([vandq_u32(live[0], t314[0])]);
			if any(&t315) {
				let t316: R<2>;
				let t317 = bits(&t315);
				if t317.count_ones() <= 2 {
					let mut t318 = [0u32; 16];
					let mut t319 = t317;
					while t319 != 0 {
						let j = t319.trailing_zeros() as usize;
						t319 &= t319 - 1;
						let t320 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
						let t321: u64 = t320 as u64;
						t318[j] = t321 as u32;
						t318[8 + j] = (t321 >> 32) as u32;
					}
					t316 = core::mem::transmute::<[u32; 16], R<2>>(t318);
				} else {
					t316 = iad27f547e8f12d89(l, lid0, t315, x43, t312);
				}
				let t322: R<1> = R([t316[0]]);
				x61 = R([vbslq_u32(t315[0], t322[0], x61[0])]);
				let t323: R<1>;
				let t324 = bits(&t315);
				if t324.count_ones() <= 2 {
					let t325 = core::mem::transmute::<R<1>, [u32; 8]>(x61);
					let mut t326 = [0u32; 8];
					let mut t327 = t324;
					while t327 != 0 {
						let j = t327.trailing_zeros() as usize;
						t327 &= t327 - 1;
						let t328 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t325[j]);
						t326[j] = t328;
					}
					t323 = core::mem::transmute::<[u32; 8], R<1>>(t326);
				} else {
					t323 = i6a103a4328dcae84(l, lid0, t315, x38, x61);
				}
				x62 = R([vbslq_u32(t315[0], t323[0], x62[0])]);
				let t329: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
					let t330 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t329 = R(core::array::from_fn(|r| vld1q_u32((t330 as *const u32).add(8 * r))));
				} else {
					let mut t331 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
						let t332 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t333 = (4u32 as usize) * 1;
						t331 = ldj_u32(|j| t332.add(j * t333) as *const u8);
					} else {
						let t334: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t335 = ix_on(t315, t334);
						t331 = ld_u32(x37 as *const u8, t335, 1);
					}
					t329 = t331;
				}
				x63 = R([vbslq_u32(t315[0], t329[0], x63[0])]);
			}
			let t336: R<1> = R([vceqq_u32(x62[0], t311[0])]);
			let t337 = splat(x44);
			let t338: R<1> = R([vcltq_u32(t312[0], t337[0])]);
			x64 = R([vandq_u32(t338[0], t336[0])]);
			let mut t339 = Z1;
			let t340: R<1> = R([vandq_u32(live[0], x64[0])]);
			let t341: R<1> = R([vbicq_u32(live[0], x64[0])]);
			{
				let t342 = splat(1u32);
				t339 = R([vbslq_u32(t340[0], t342[0], t339[0])]);
			}
			{
				t339 = R([vbslq_u32(t341[0], t230[0], t339[0])]);
			}
			let t343 = i018b428c2fa13817(l, lid0, live, t339, x30, x31, arg29);
			let t344 = iota(0u32);
			let t345 = ix_on(live, t344);
			x65_0 = ld_u32((t343.as_ptr() as *const u8) as *const u8, t345, 8);
			let t346 = ix_on(live, t344);
			x65_4 = ld_u32((t343.as_ptr() as *const u8).wrapping_add(4) as *const u8, t346, 8);
			let t347 = i018b428c2fa13817(l, lid0, live, x63, x30, x31, arg29);
			let t348 = ix_on(live, t344);
			x66_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t348, 8);
			let t349 = ix_on(live, t344);
			x66_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t349, 8);
			let t350 = splat(x52);
			let t351: R<1> = R([vcltq_u32(x58[0], t350[0])]);
			let mut t352 = Z1;
			let t353: R<1> = R([vandq_u32(live[0], t351[0])]);
			let t354: R<1> = R([vbicq_u32(live[0], t351[0])]);
			{
				let t355 = splat(x52);
				let t356: R<1> = R([vsubq_u32(t355[0], x58[0])]);
				let t357: R<1> = R([vcltq_u32(t356[0], x65_4[0])]);
				let mut t358 = Z1;
				let t359: R<1> = R([vandq_u32(t353[0], t357[0])]);
				let t360: R<1> = R([vbicq_u32(t353[0], t357[0])]);
				{
					let t361 = splat(x52);
					let t362: R<1> = R([vsubq_u32(t361[0], x58[0])]);
					t358 = R([vbslq_u32(t359[0], t362[0], t358[0])]);
				}
				{
					t358 = R([vbslq_u32(t360[0], x65_4[0], t358[0])]);
				}
				t352 = R([vbslq_u32(t353[0], t358[0], t352[0])]);
			}
			{
				t352 = R([vbslq_u32(t354[0], t230[0], t352[0])]);
			}
			x67 = t352;
			let t363: R<1> = R([vceqq_u32(t229[0], t230[0])]);
			let t364: R<1> = R([vandq_u32(live[0], t363[0])]);
			{
				x68 = 0u32;
				let mut t365 = t364;
				loop {
					let t366 = splat(x68);
					let t367: R<1> = R([vcltq_u32(t366[0], x67[0])]);
					t365 = R([vandq_u32(t365[0], t367[0])]);
					if !any(&t365) { break; }
					x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t365) { (arg29_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
					if any(&t365) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t368: R<1> = R([vandq_u32(t365[0], live[0])]);
					let t369 = x68;
					x68 = x68.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t370 = splat(x44);
			let t371: R<1> = R([vcltq_u32(t312[0], t370[0])]);
			let t372: R<1> = R([vandq_u32(live[0], t371[0])]);
			if any(&t372) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t373: R<1> = R([vcneq_u32(x62[0], t311[0])]);
				let mut t374 = Z1;
				let t375: R<1> = R([vandq_u32(t372[0], t373[0])]);
				let t376: R<1> = R([vbicq_u32(t372[0], t373[0])]);
				{
					t374 = R([vbslq_u32(t375[0], x62[0], t374[0])]);
				}
				if any(&t376) {
					let t377 = splat(x52);
					let t378: R<1> = R([vcltq_u32(x70[0], t377[0])]);
					let mut t379 = Z1;
					let t380: R<1> = R([vandq_u32(t376[0], t378[0])]);
					let t381: R<1> = R([vbicq_u32(t376[0], t378[0])]);
					if any(&t380) {
						let t382 = splat(1u32);
						let t383: R<1> = R([vaddq_u32(t382[0], x65_0[0])]);
						let t384 = ix_on(t380, t383);
						let t385 = arg29_x28 as *const u32;
						let mut t386 = Z1;
						let t387 = words1(t384);
						t386 = ldj_u32(|j| t385.add(t387[j] as usize) as *const u8);
						t379 = R([vbslq_u32(t380[0], t386[0], t379[0])]);
					}
					{
						let t388 = splat(x52);
						let t389: R<1> = R([vsubq_u32(x70[0], t388[0])]);
						let t390 = splat(x46);
						let t391: R<1> = R([vmulq_u32(t389[0], t390[0])]);
						let t392 = splat(x56);
						let t393: R<1> = R([vaddq_u32(t392[0], t391[0])]);
						t379 = R([vbslq_u32(t381[0], t393[0], t379[0])]);
					}
					t374 = R([vbslq_u32(t376[0], t379[0], t374[0])]);
				}
				x71 = t374;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t394 = splat(4u32);
				let t395: R<1> = R([vaddq_u32(x71[0], t394[0])]);
				let t396 = words1(t395);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t396[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t397 = splat(0u16 as u32);
					let t398 = words1(x71);
					stj_u16(t372, t397, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t398[j] as usize * 1));
					let t399 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t400 = splat(24u32);
				let t401: R<1> = R([vaddq_u32(x71[0], t400[0])]);
				let t402 = splat(8u32);
				let t403 = words1(t401);
				stj_u32(t372, t402, |j| (x38 as *mut u8).add(t403[j] as usize * 1));
				let t404 = splat(28u32);
				let t405: R<1> = R([vaddq_u32(x71[0], t404[0])]);
				let t406 = words1(t405);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t406[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t407: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t408: R<1>;
					let t409 = bits(&t372);
					if t409.count_ones() <= 2 {
						let t410 = core::mem::transmute::<R<1>, [u32; 8]>(t407);
						let mut t411 = [0u32; 8];
						let mut t412 = t409;
						while t412 != 0 {
							let j = t412.trailing_zeros() as usize;
							t412 &= t412 - 1;
							let t413 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t410[j], x74);
							t411[j] = t413;
						}
						t408 = core::mem::transmute::<[u32; 8], R<1>>(t411);
					} else {
						t408 = i5fdf03a2f2800d07(l, lid0, t372, x37, x44, x45, t407, x74);
					}
					let t414: R<1>;
					let t415 = bits(&t372);
					if t415.count_ones() <= 2 {
						let t416 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
						let mut t417 = [0u32; 8];
						let mut t418 = t415;
						while t418 != 0 {
							let j = t418.trailing_zeros() as usize;
							t418 &= t418 - 1;
							let t419 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t416[j], x74);
							t417[j] = t419;
						}
						t414 = core::mem::transmute::<[u32; 8], R<1>>(t417);
					} else {
						t414 = i5fdf03a2f2800d07(l, lid0, t372, x37, x44, x45, x72, x74);
					}
					let t420: R<1> = R([vsubq_u32(t408[0], t414[0])]);
					let t421 = splat(32u32);
					let t422: R<1> = R([vaddq_u32(x71[0], t421[0])]);
					let t423 = splat(4u32.wrapping_mul(x74));
					let t424: R<1> = R([vaddq_u32(t422[0], t423[0])]);
					let t425 = words1(t424);
					stj_u32(t372, t420, |j| (x38 as *mut u8).add(t425[j] as usize * 1));
					let t426 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t427 = words1(x71);
				stj_u32(t372, x61, |j| (x38 as *mut u8).add(t427[j] as usize * 1));
				let t428: R<1> = R([vandq_u32(t372[0], x64[0])]);
				if any(&t428) {
					ie8f8128b357cb2d3(l, lid0, t428, x38, x71);
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x59 = x59.wrapping_add(x31);
		}
		let t429: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t430: R<1> = R([vandq_u32(live[0], t429[0])]);
		{
			if any(&t430) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
			if ((x47) > (x52)) {
				if any(&t430) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `room_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04309d290fcbb4ea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: &mut [R<1>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i5f4830cc04e63d03(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4: R<1> = R([vaddq_u32(x3[0], t3[0])]);
		let t5 = ix_on(live, t4);
		x5 = ld_u32(x0 as *const u8, t5, 1);
		let mut t6 = live;
		loop {
			let t7 = splat(x4);
			let t8: R<1> = R([vcltq_u32(t7[0], x5[0])]);
			let t9 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
			t6 = R([vandq_u32(t6[0], t10[0])]);
			if !any(&t6) { break; }
			let t11 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = splat(32u32);
			let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
			let t14 = splat(4u32.wrapping_mul(x4));
			let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
			let t16 = ix_on(t6, t15);
			let t17 = ld_u32(x0 as *const u8, t16, 1);
			let t18: R<1> = R([vaddq_u32((*x2)[t11][0], t17[0])]);
			(*x2)[t11] = R([vbslq_u32(t6[0], t18[0], (*x2)[t11][0])]);
			let t19: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `ix_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04b18f7fbf08dd5f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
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
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x6 = x4.wrapping_mul(16u32);
	x7 = x5.checked_div(x6).unwrap_or(0).wrapping_mul(x6);
	x8 = x5.checked_div(x4).unwrap_or(0).wrapping_mul(x4);
	x9 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	x10 = x7.wrapping_add(x5.wrapping_sub(x8));
	let t0: u32;
	if (((x3).wrapping_sub(x7)) < (x6)) {
		t0 = x3;
	} else {
		t0 = x7.wrapping_add(x6);
	}
	x11 = t0;
	x12 = x7;
	't1: loop {
		if !(x12 < x11) { break; }
		't2: {
			if ((x12) == (x8)) {
				break 't2;
			}
			x13 = x12;
			let t3: u32;
			if (((x11).wrapping_sub(x12)) < (x4)) {
				t3 = x11;
			} else {
				t3 = x12.wrapping_add(x4);
			}
			x14 = t3;
			loop {
				if !(x13 < x14) { break; }
				x15 = x13.wrapping_add(x14).checked_div(2u32).unwrap_or(0);
				let t4: u32 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x15)) as u64) as usize) as *const u32).read_unaligned();
				let t5 = i332ef09b66d5407e(l, lid0, splat(u32::MAX), x0, t4, x9);
				if t5 {
					x13 = x15.wrapping_add(1u32);
				} else {
					x14 = x15;
				}
			}
			x10 = x10.wrapping_add(x13.wrapping_sub(x12));
		}
		x12 = x12.wrapping_add(x4);
	}
	res = x10;
	return res;
}

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i050c1527b0fb14a8(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ic9deee825a866634(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i78df46c8ce970ecf(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i055efe942d03c7e3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 40u32);
	let t1: R<1> = R([vmulq_u32(x4[0], t0[0])]);
	let t2 = i2571a5c6cd69b7f4(l, lid0, live, x0, x1, x2, 0u32);
	x5 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t3 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 4u32);
	let t4: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	let t6 = splat(1024u32);
	x6 = idac1e0f63776b4cc(l, lid0, live, t5, t6);
	let t7 = i2571a5c6cd69b7f4(l, lid0, live, x0, x1, x2, x3);
	let t8: R<1> = R([vmulq_u32(x6[0], t7[0])]);
	res = R([vaddq_u32(x5[0], t8[0])]);
	return res;
}

/// `chunks_hold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0574360066bd113d(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = ib4bfce1b1ede9047(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05aa12b45ef2c76e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>) -> R<2> {
	let [mut x4, mut x6, mut x7] = [Z1; 3];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(4294967295u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x4 = R([vsubq_u32(x3[0], t4[0])]);
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = id9238cc9b15c5ad0(l, lid0, splat(u32::MAX), x0, x1, x2, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[8 + j] = vgetq_lane_u32::<0>(t10[1]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t8);
		} else {
			let t11 = splat64(x0 as usize as u64);
			let t12 = splat64(x1 as usize as u64);
			let t13 = splat64(x2 as usize as u64);
			t5 = idd4a55f94a692048(l, lid0, live, t11, t12, t13, x4);
		}
		x5 = t5;
		let t14: R<1> = R([vandq_u32(x5[0], t4[0])]);
		let t15 = eq64(cat_w(t14, Z1), splat64(0u64));
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		{
			let t17 = cat_w(lo(x4), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t17[r], res[r])));
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		if any(&live) {
			let t18 = shr64(x5, 2u64 as u32);
			x6 = R([t18[0]]);
			let t19: R<1> = R([vsubq_u32(x6[0], t4[0])]);
			let t20: R<1> = R([vcgeq_u32(t19[0], x3[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t22 = splat64(4294967295u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t21[0], t22[r], res[r])));
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				x7 = R([vsubq_u32(x3[0], x6[0])]);
				let t23 = splat(2u32);
				let t24: R<1> = R([vandq_u32(x5[0], t23[0])]);
				let t25 = ne64(cat_w(t24, Z1), splat64(0u64));
				let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
				{
					let t27 = cat_w(lo(x7), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], res[r])));
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				if any(&live) {
					let t28: R<1> = R([vceqq_u32(x7[0], t0[0])]);
					let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
					{
						let t30 = splat64(4294967295u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t29[0], t30[r], res[r])));
						live = R([vbicq_u32(live[0], t29[0])]);
					}
					if any(&live) {
						let t31: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t32 = splat(t31 as u32);
						let t33 = splat((t31 >> 32) as u32);
						let t34: R<1> = R([vorrq_u32(t32[0], x7[0])]);
						let t35 = cat_w(t34, lo(t33));
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `killed_above`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05b064b23d6287f6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ie174ad2e57fa1290(l, lid0, t0, x0.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x2, x3);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		let t6: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_sym_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05c981a15f51404a(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[2] + splat64(344u64);
	let t1 = lda_u32(t0, live);
	let t2 = (*x0)[2] + splat64(348u64);
	let t3 = lda_u32(t2, live);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5 = splat(7u32);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7 = splat(!7u32);
	let t8: R<1> = R([vandq_u32(t6[0], t7[0])]);
	let t9 = splat(488u32);
	let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
	let t11 = splat(8u32);
	let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
	let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
	res = cat_w(lo(t13), Z1);
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i063dfadfd87d1465(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0678b266823c81a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06df6787fb4dfcae(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i219b64a821183566(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t17 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t18 = if0f919d1e21f7900(l, lid0, live, t15, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t16.as_ptr() as *const u32).read_unaligned().wrapping_mul(t17));
		let t19 = if564251c6af5ebfb(l, lid0, live, t12.as_ptr());
		let t20 = splat(t19.wrapping_add(8u32));
		let t21: R<1> = R([vcltq_u32(t1[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23: R<1>;
			let t24 = bits(&t22);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 8];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = if564251c6af5ebfb(l, lid0, splat(u32::MAX), t12.as_ptr());
					t25[j] = t27;
				}
				t23 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				let t28 = if564251c6af5ebfb(l, lid0, t22, t12.as_ptr());
				t23 = splat(t28);
			}
			let t29 = iddf32ab631c1516c(l, lid0, t22, x35, t23);
			let t30 = bits(&t22);
			if t30.count_ones() <= 2 {
				let mut t31 = t30;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if06b8ef10f4b7d90(l, lid0, x35, t18.as_ptr(), t29.as_ptr(), x32.wrapping_add(j as u32));
				}
			} else {
				i7fd2ed423a87bfe5(l, lid0, t22, x35, t18.as_ptr(), t29.as_ptr(), x32);
			}
		}
		let t32 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t33 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t34 = splat((t32.as_ptr() as *const u32).read_unaligned().wrapping_mul(t33));
		let t35: R<1> = R([vcltq_u32(t1[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			let t37 = id0bc0e032c7d5e0c(l, lid0, t36, t12.as_ptr(), x35);
			let t38: R<1>;
			let t39 = bits(&t36);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
					t40[j] = t42;
				}
				t38 = core::mem::transmute::<[u32; 8], R<1>>(t40);
			} else {
				let t43 = ied48224a11c59d7f(l, lid0, t36, (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
				t38 = splat(t43);
			}
			let t44 = bits(&t36);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i4f3a8fe7de368d80(l, lid0, x35, t18.as_ptr(), t37.as_ptr(), t45[j], x32.wrapping_add(j as u32));
				}
			} else {
				i2b92c8cd8f92ec11(l, lid0, t36, x35, t18.as_ptr(), t37.as_ptr(), t38, x32);
			}
		}
	}
}

/// `row_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0795a6e92a798c63(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: R<1>, x3: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = if138dfeab596456a(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i92d6e58a580f7487(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t6 = lt64s(x6, x7);
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07a7c6a3bd7b0621(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = idca0ce2b1f0451bc(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0, x1);
	return res;
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i080fc3b2be3fca85(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	let t0 = ied3c770049275e5b(l, lid0, x0, x1);
	res = t0 as i64;
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0811a12302195364(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `clif_f17_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i086437a5d2b673ab(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>, x4: R<1>, x5: u32, x6: u32, x7: R<1>) -> R<1> {
	let mut x8 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i1ef9772dd28e060c(l, lid0, live, x0, &mut (*x1), x2, x5);
	let t1: R<1> = R([vaddq_u32(t0[0], x4[0])]);
	x8 = ibb83af5f8487db75(l, lid0, live, x0, &mut (*x1), x2, x3, t1);
	let t2 = splat(255u32);
	let t3: R<1> = R([vcneq_u32(x8[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x8[0], t4[0])]);
	}
	if any(&t6) {
		let t7 = ibca73547d2ce5fb6(l, lid0, t6, x0, &mut (*x1), x2, x6, x7);
		t4 = R([vbslq_u32(t6[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08dac803e70855a1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i63ae44a0da7f60c9(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x3[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `cache_open_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i090b383f9f9a75a6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i092b139b10c0a1cb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(204usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i65c1e27605a5ff7c(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

