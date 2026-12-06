//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_colset`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bd796c3afc4e9c0(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	let t0 = Z1;
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x0[0])]);
		let t4 = splat(if x4 < 16u32 { u32::MAX } else { 0 });
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		t1 = R([vandq_u32(t1[0], t5[0])]);
		if !any(&t1) { break; }
		let t6: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((x4 & 31) as i32)))]);
		let t7 = splat(1u32);
		let t8: R<1> = R([vandq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vcneq_u32(t8[0], t0[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		{
			let t11 = splat(4u32);
			let t12: R<1> = R([vmulq_u32(t11[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = shlv64(splat64(x4 as u64), t13);
			let t15 = x3 | t14;
			x3 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t15[r], x3[r])));
			let t16: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t7[0])]);
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t10[0], t16[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		}
		let t17: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bf0e2360d1269d2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i40fa696889852631(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `runs_sign`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c16358baa90b734(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `sk_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c4d590024900caa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x11, mut x12] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x4 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	x5 = i29557fe04999b2a7(l, lid0, live, x3);
	i8a9a5e70d8177ca8(l, lid0, live, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		i1d3b6fefd414058f(l, lid0, live, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			ibc27f6f1b4d57d64(l, lid0, live, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = if4ff76c662f2ffb5(l, lid0, live, x0, x1, x2 as i64);
				let t2 = ne64(t1, splat64(0i64 as u64));
				let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
				{
					live = R([vbicq_u32(live[0], t3[0])]);
				}
				if any(&live) {
					x6 = 0u32;
					loop {
						if !(x6 < 256u32) { break; }
						(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
						let t4 = x6;
						x6 = x6.wrapping_add(1u32);
					}
					x7 = 0u32;
					't5: loop {
						if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
						't6: {
							if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
								break 't6;
							}
							let t7: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
							x8 = i39a4a961c3a90a2e(l, lid0, live, t7);
							x9 = i3baf8410a39a5cfd(l, lid0, live, x8);
							x10 = i1b82f67f19904546(l, lid0, live, x8);
							if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
								(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
							}
						}
						let t8 = x7;
						x7 = x7.wrapping_add(1u32);
					}
				}
			} else {
				x11 = if322c36acae7367f(l, lid0, live, x4, x5);
				let t9 = ix_on(live, x11);
				let t10 = x0.wrapping_add(51536usize) as *const u32;
				let mut t11 = Z1;
				let t12 = words1(t9);
				t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
				let t13 = splat(x2 as u32);
				let t14: R<1> = R([vcgtq_u32(t11[0], t13[0])]);
				let mut t15 = Z1;
				let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
				let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
				if any(&t16) {
					let t18 = ix_on(t16, x11);
					let t19 = x0.wrapping_add(51536usize) as *const u32;
					let mut t20 = Z1;
					let t21 = words1(t18);
					t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
					let t22 = splat(x2 as u32);
					let t23: R<1> = R([vsubq_u32(t20[0], t22[0])]);
					t15 = R([vbslq_u32(t16[0], t23[0], t15[0])]);
				}
				{
					let t24 = Z1;
					t15 = R([vbslq_u32(t17[0], t24[0], t15[0])]);
				}
				let t25 = words1(x11);
				stj_u32(live, t15, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t25[j] as usize) as *mut u8);
				let t26 = splat(32u32);
				let t27: R<1> = R([vcltq_u32(x5[0], t26[0])]);
				let mut t28 = Z1;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				{
					t28 = R([vbslq_u32(t29[0], x5[0], t28[0])]);
				}
				{
					t28 = R([vbslq_u32(t30[0], t26[0], t28[0])]);
				}
				x12 = t28;
				let t31 = ix_on(live, x11);
				let t32 = x0.wrapping_add(51536usize) as *const u32;
				let mut t33 = Z1;
				let t34 = words1(t31);
				t33 = ldj_u32(|j| t32.add(t34[j] as usize) as *const u8);
				let t35 = Z1;
				let t36: R<1> = R([vceqq_u32(t33[0], t35[0])]);
				let t37 = ix_on(live, x4);
				let t38 = ld_u8(x0.wrapping_add(80usize) as *const u8, t37, 1);
				let t39: R<1> = R([vcgeq_u32(x12[0], t38[0])]);
				let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					let t42 = i4fcc8480e509d425(l, lid0, t41, x0, x4);
					let t43 = words1(x4);
					stj_u8(t41, t42, |j| (x0.wrapping_add(80usize) as *mut u8).add(t43[j] as usize * 1));
				}
			}
		}
	}
}

/// `runs_row_digest`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c5d84544a6fd7f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i6cd760f636978dbc(l, lid0, live, x0);
	loop {
		let t0 = splat(x3);
		let t1: R<1> = R([vcltq_u32(t0[0], x4[0])]);
		let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
		if !any(&t2) { break; }
		let t3 = splat(x3);
		let t4 = ida10d64194e4ab8c(l, lid0, live, x0, x1, t3);
		let t5 = splat64(0u64);
		x2 = i9746db4fcee249a6(l, lid0, live, t5, 0u32, x2, t4);
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t7 = splat64(0u64);
	let t8 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t7, 0u32, x2, t8);
	return res;
}

/// `scan_marked`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c5feefa5ebdf020(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1> = R([vaddq_u32(x2[0], t0[0])]);
		x3 = R([vsubq_u32(x3[0], t5[0])]);
		let t6: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-1))]);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = ie94bf0d23aeb4259(l, lid0, live, t14, t6);
		}
		let t15: R<1> = R([t7[0]]);
		let t16: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t17 = splat(4u32);
		let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
		let t19: R<1> = R([vaddq_u32(t15[0], t18[0])]);
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
		let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			let t27 = splat(4294967295u32);
			let t28: R<1> = R([vceqq_u32(x4[0], t27[0])]);
			let t29: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
			t24 = R([vbslq_u32(t25[0], t29[0], t24[0])]);
		}
		{
			let t30 = splat(4294967295u32);
			let t31: R<1> = R([vceqq_u32(x4[0], t30[0])]);
			let t32 = splat(4294967294u32);
			let t33: R<1> = R([vceqq_u32(x4[0], t32[0])]);
			let t34: R<1> = R([vorrq_u32(t31[0], t33[0])]);
			let t35: R<1> = R([vshrq_n_u32::<31>(t34[0])]);
			t24 = R([vbslq_u32(t26[0], t35[0], t24[0])]);
		}
		let t36: R<1> = R([vtstq_u32(t24[0], t24[0])]);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_enckeys`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c6c1f2643d7aea8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 192);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = idc2914815d225fed(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = i22627972c4818d3f(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = i22627972c4818d3f(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i8173a8c2b63de0e2(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = i22627972c4818d3f(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = i22627972c4818d3f(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = i07eca2b3f0d3f7ef(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 8];
			let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x13_8);
			for j in 0..8 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = iaa4a33f2b90f3199(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 8];
			let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x14_8);
			for j in 0..8 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[8 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i4d053d48d59f3043(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = ibb7674d75d83d8a0(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t75, 192);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t85, 192);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t91, 192);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t97, 192);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t103, 192);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t109, 192);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cab5a160a1e53f8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 192);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 192);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i1fa6862af16d3223(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 192);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 192);
			let t24 = ie66e47c31f67939d(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = ie6dfbb56dc12d7be(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cabb754ab9abeab(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cba9b614f67d330(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i1a98d90487dd19e9(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `chains_measure_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cdd5e354864c1ba(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ifd77f6a840449886(l, lid0, live, t11.as_ptr(), t12, x10);
	}
}

/// `ukl_sg_shuffle_up_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ce004b41c940797(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `hp_pop_near`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cea641c74e215b6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z1; 3];
	let [mut x3, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1: R<1> = R([vsubq_u32(x2[0], t0[0])]);
	let t2 = x2;
	x2 = t1;
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(x2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		res = R([vbslq_u32(t5[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t6 = iota(x1i);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x1b as *const u8, t7, 8);
		let t9 = splat(8u32);
		let t10: R<1> = R([vmulq_u32(t9[0], x2[0])]);
		let t11: R<1> = R([vaddq_u32(t8[0], t10[0])]);
		let t12 = ix_on(live, t11);
		x3 = ld_u64(x0 as *const u8, t12, 1);
		x4 = t3;
		let mut t13 = live;
		let mut t14 = Z1;
		loop {
			let t15 = splat(if true { u32::MAX } else { 0 });
			t13 = R([vandq_u32(vbicq_u32(t13[0], t14[0]), t15[0])]);
			if !any(&t13) { break; }
			let t16 = splat(4294967295u32);
			x5 = t16;
			x6 = 1u32;
			loop {
				if !(x6 <= 2u32) { break; }
				let t17 = splat(2u32);
				let t18: R<1> = R([vmulq_u32(t17[0], x4[0])]);
				let t19 = splat(x6);
				let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
				x7 = R([vmulq_u32(t17[0], t20[0])]);
				let t21: R<1> = R([vcltq_u32(x7[0], x2[0])]);
				let t22: R<1> = R([vandq_u32(t13[0], t21[0])]);
				let mut t23: R<1> = t21;
				if any(&t22) {
					let t24: R<1> = R([vceqq_u32(x5[0], t16[0])]);
					let t25: R<1> = R([vbicq_u32(t22[0], t24[0])]);
					let mut t26: R<1> = t24;
					if any(&t25) {
						let t27 = ix_on(t25, t6);
						let t28 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t27, 8);
						let t29 = ix_on(t25, t6);
						let t30 = ld_u32(x1b as *const u8, t29, 8);
						let t31: R<1> = R([vmulq_u32(t9[0], x7[0])]);
						let t32: R<1> = R([vaddq_u32(t30[0], t31[0])]);
						let t33 = ix_on(t25, t32);
						let t34 = ld_u64(x0 as *const u8, t33, 1);
						let t35 = ix_on(t25, t6);
						let t36 = ld_u32(x1b as *const u8, t35, 8);
						let t37: R<1> = R([vmulq_u32(t9[0], x5[0])]);
						let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
						let t39 = ix_on(t25, t38);
						let t40 = ld_u64(x0 as *const u8, t39, 1);
						let t41: R<1>;
						let t42 = bits(&t25);
						if t42.count_ones() <= 2 {
							let t43 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
							let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
							let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
							let mut t46 = [0u32; 8];
							let mut t47 = t42;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t43[j], ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64);
								t46[j] = if t48 { u32::MAX } else { 0 };
							}
							t41 = core::mem::transmute::<[u32; 8], R<1>>(t46);
						} else {
							t41 = ibc9696348bf0613f(l, lid0, t25, t28, t34, t40);
						}
						t26 = R([vbslq_u32(t25[0], t41[0], t26[0])]);
					}
					t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
				}
				let t49: R<1> = R([vandq_u32(t13[0], t23[0])]);
				{
					x5 = R([vbslq_u32(t49[0], x7[0], x5[0])]);
				}
				let t50 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t51: R<1> = R([vceqq_u32(x5[0], t16[0])]);
			let t52: R<1> = R([vbicq_u32(t13[0], t51[0])]);
			let mut t53: R<1> = t51;
			if any(&t52) {
				let t54 = ix_on(t52, t6);
				let t55 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t54, 8);
				let t56 = ix_on(t52, t6);
				let t57 = ld_u32(x1b as *const u8, t56, 8);
				let t58: R<1> = R([vmulq_u32(t9[0], x5[0])]);
				let t59: R<1> = R([vaddq_u32(t57[0], t58[0])]);
				let t60 = ix_on(t52, t59);
				let t61 = ld_u64(x0 as *const u8, t60, 1);
				let t62: R<1>;
				let t63 = bits(&t52);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t55);
					let t65 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
					let mut t67 = [0u32; 8];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t64[j], ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64);
						t67[j] = if t69 { u32::MAX } else { 0 };
					}
					t62 = core::mem::transmute::<[u32; 8], R<1>>(t67);
				} else {
					t62 = ibc9696348bf0613f(l, lid0, t52, t55, t61, x3);
				}
				let t70: R<1> = R([vmvnq_u32(t62[0])]);
				t53 = R([vbslq_u32(t52[0], t70[0], t53[0])]);
			}
			let t71: R<1> = R([vandq_u32(t13[0], t53[0])]);
			if any(&t71) {
				t14 = R([vorrq_u32(t14[0], t71[0])]);
			}
			let t72: R<1> = R([vbicq_u32(vandq_u32(t13[0], live[0]), t14[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t6);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75: R<1> = R([vmulq_u32(t9[0], x5[0])]);
				let t76: R<1> = R([vaddq_u32(t74[0], t75[0])]);
				let t77 = ix_on(t72, t76);
				let t78 = ld_u64(x0 as *const u8, t77, 1);
				let t79 = ix_on(t72, t6);
				let t80 = ld_u32(x1b as *const u8, t79, 8);
				let t81 = splat(2u32);
				let t82: R<1> = R([vmulq_u32(t81[0], x4[0])]);
				let t83: R<1> = R([vmulq_u32(t9[0], t82[0])]);
				let t84: R<1> = R([vaddq_u32(t80[0], t83[0])]);
				let t85 = words1(t84);
				stj_u64(t72, t78, |j| (x0 as *mut u8).add(t85[j] as usize * 1));
				let t86: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-1))]);
				x4 = R([vbslq_u32(t72[0], t86[0], x4[0])]);
				let t87: R<1> = R([vaddq_u32(x5[0], t0[0])]);
				let t88: R<1> = R([vcltq_u32(t87[0], x2[0])]);
				let t89: R<1> = R([vandq_u32(t72[0], t88[0])]);
				let mut t90: R<1> = t88;
				if any(&t89) {
					let t91 = ix_on(t89, t6);
					let t92 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t91, 8);
					let t93 = ix_on(t89, t6);
					let t94 = ld_u32(x1b as *const u8, t93, 8);
					let t95: R<1> = R([vaddq_u32(x5[0], t0[0])]);
					let t96: R<1> = R([vmulq_u32(t9[0], t95[0])]);
					let t97: R<1> = R([vaddq_u32(t94[0], t96[0])]);
					let t98 = ix_on(t89, t97);
					let t99 = ld_u64(x0 as *const u8, t98, 1);
					let t100: R<1>;
					let t101 = bits(&t89);
					if t101.count_ones() <= 2 {
						let t102 = core::mem::transmute::<R<1>, [u32; 8]>(t92);
						let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t99);
						let t104 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
						let mut t105 = [0u32; 8];
						let mut t106 = t101;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t102[j], ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64, ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64);
							t105[j] = if t107 { u32::MAX } else { 0 };
						}
						t100 = core::mem::transmute::<[u32; 8], R<1>>(t105);
					} else {
						t100 = ibc9696348bf0613f(l, lid0, t89, t92, t99, x3);
					}
					t90 = R([vbslq_u32(t89[0], t100[0], t90[0])]);
				}
				let t108: R<1> = R([vandq_u32(t72[0], t90[0])]);
				if any(&t108) {
					let t109 = ix_on(t108, t6);
					let t110 = ld_u32(x1b as *const u8, t109, 8);
					let t111: R<1> = R([vaddq_u32(x5[0], t0[0])]);
					let t112: R<1> = R([vmulq_u32(t9[0], t111[0])]);
					let t113: R<1> = R([vaddq_u32(t110[0], t112[0])]);
					let t114 = ix_on(t108, t113);
					x8 = ld_u64(x0 as *const u8, t114, 1);
					let t115 = ix_on(t108, t6);
					let t116 = ld_u32(x1b as *const u8, t115, 8);
					let t117: R<1> = R([vaddq_u32(x5[0], t0[0])]);
					let t118: R<1> = R([vmulq_u32(t9[0], t117[0])]);
					let t119: R<1> = R([vaddq_u32(t116[0], t118[0])]);
					let t120 = words1(t119);
					stj_u64(t108, x3, |j| (x0 as *mut u8).add(t120[j] as usize * 1));
					x3 = R(core::array::from_fn(|r| vbslq_u32(t108[0], x8[r], x3[r])));
				}
			}
			let t121: R<1> = R([vbicq_u32(vandq_u32(t13[0], live[0]), t14[0])]);
		}
		let t122 = ix_on(live, t6);
		let t123 = ld_u32(x1b as *const u8, t122, 8);
		let t124 = splat(2u32);
		let t125: R<1> = R([vmulq_u32(t124[0], x4[0])]);
		let t126: R<1> = R([vmulq_u32(t9[0], t125[0])]);
		let t127: R<1> = R([vaddq_u32(t123[0], t126[0])]);
		let t128 = words1(t127);
		stj_u64(live, x3, |j| (x0 as *mut u8).add(t128[j] as usize * 1));
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_enc_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d073d19c711a448(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifea3ba90162081d4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifea3ba90162081d4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_entries`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d154bedb7f4de09(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, t6);
		t4 = R([vbslq_u32(t6[0], t11[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `sk_label_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d3b6fefd414058f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ib7c24f594b631e17(l, lid0, live, x1);
	let t2: R<1> = R([vmvnq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x3 = i6530994c99f3902c(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z2;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x2_w[r], t6[r])));
		}
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x4[r], t6[r])));
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vorrq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[8 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words1(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27: R<1> = R([vandq_u32(live[0], t26[0])]);
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `ch_part_sizes`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d81a9b3695db628(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32, x5: R<1>, x6: R<1>, x7: R<1>, x8: &mut R<1>, x9: &mut R<1>, x10: &mut R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x12 = [[0u8; 208]; 8];
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x21] = [Z1; 6];
	let [mut x14, mut x15, mut x16, mut x17] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x11 = t0;
	(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = if744221f5e55cc53(l, lid0, live, x0, x2, x3);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x13 = idbb6018b887d2e5d(l, lid0, live, x12.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x13[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = splat64(x1 as usize as u64);
		let t8 = splat(x4);
		let t9 = icc5dad27e794daca(l, lid0, t3, x0, t7, t8, x5, x13);
		let t10: R<1> = R([vmvnq_u32(t9[0])]);
		let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
		if any(&t11) {
			t6 = R([vorrq_u32(t6[0], t11[0])]);
		}
		let t12: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t12) {
			x14 = i28f2cc2fe7408237(l, lid0, t12, x0, x13);
			x15 = ia88efc4e3f2d8073(l, lid0, t12, x0, x13);
			let t13 = splat64(a0 as usize as u64);
			let t14 = splat(a1);
			let t15 = splat(4u32);
			x16 = ie66e47c31f67939d(l, lid0, t12, t13, t14, x13, t15);
			let t16 = splat(5u32);
			x17 = ie66e47c31f67939d(l, lid0, t12, t13, t14, x13, t16);
			x18 = ie8e949bf2fc88d66(l, lid0, t12, x0, x2, x3, x14, x15);
			let t17 = x11;
			x11 = R([vsubq_u32(x11[0], t12[0])]);
			let t18: R<2>;
			let t19 = bits(&t12);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 16];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
					let t23: u64 = t22 as u64;
					t20[j] = t23 as u32;
					t20[8 + j] = (t23 >> 32) as u32;
				}
				t18 = core::mem::transmute::<[u32; 16], R<2>>(t20);
			} else {
				let t24 = i33c18fc931fb820f(l, lid0, t12, x1, 28u32);
				t18 = splat64(t24 as u64);
			}
			let t25 = eq64(x16, t18);
			let t26: R<1> = R([vandq_u32(t12[0], t25[0])]);
			{
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
					let mut t32 = [0u32; 8];
					let mut t33 = t28;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i961c7704632f6b18(l, lid0, splat(u32::MAX), x1, t29[j], t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
						t32[j] = t34;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					t27 = i464d7e76580f78b7(l, lid0, t26, t35, x6, x7, x14);
				}
				x19 = t27;
				let t36: R<1> = R([vceqq_u32(x19[0], t4[0])]);
				let mut t37 = Z1;
				let t38: R<1> = R([vandq_u32(t26[0], t36[0])]);
				let t39: R<1> = R([vbicq_u32(t26[0], t36[0])]);
				{
					t37 = R([vbslq_u32(t38[0], t0[0], t37[0])]);
				}
				if any(&t39) {
					let t40: R<1>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut t43 = [0u32; 8];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t42[j], 12u32);
							t43[j] = t45;
						}
						t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
					} else {
						let t46 = splat64(x1 as usize as u64);
						t40 = ie9dee7158312ecf0(l, lid0, t39, t46, x19, 12u32);
					}
					t37 = R([vbslq_u32(t39[0], t40[0], t37[0])]);
				}
				let t47 = splat(1u32);
				let t48: R<1> = R([vaddq_u32(t37[0], t47[0])]);
				let t49: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t48[0])]);
				(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t26[0], t49[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
				let t50: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t47[0])]);
				(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t26[0], t50[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
				let t51: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0], t47[0])]);
				(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t26[0], t51[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
			}
			let t52: R<1> = R([vbicq_u32(t12[0], t25[0])]);
			{
				let t53: R<2>;
				let t54 = bits(&t52);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
						let t58: u64 = t57 as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
				} else {
					let t59 = i33c18fc931fb820f(l, lid0, t52, x1, 27u32);
					t53 = splat64(t59 as u64);
				}
				let t60 = eq64(x16, t53);
				let t61: R<1> = R([vandq_u32(t52[0], t60[0])]);
				{
					let t62: R<1> = R([vceqq_u32(x18[0], t0[0])]);
					let mut t63 = Z1;
					let t64: R<1> = R([vandq_u32(t61[0], t62[0])]);
					let t65: R<1> = R([vbicq_u32(t61[0], t62[0])]);
					{
						t63 = R([vbslq_u32(t64[0], t0[0], t63[0])]);
					}
					{
						let t66 = splat(1u32);
						let t67: R<1> = R([vsubq_u32(x18[0], t66[0])]);
						t63 = R([vbslq_u32(t65[0], t67[0], t63[0])]);
					}
					let t68: R<1>;
					let t69 = bits(&t61);
					if t69.count_ones() <= 2 {
						let t70 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
						let t71 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
						let mut t72 = [0u32; 8];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), x1, ((t70[8 + j] as u64) << 32 | t70[j] as u64) as i64, t71[j]);
							t72[j] = t74;
						}
						t68 = core::mem::transmute::<[u32; 8], R<1>>(t72);
					} else {
						let t75 = splat64(x1 as usize as u64);
						t68 = ib78d51f9eb30ea9d(l, lid0, t61, t75, x17, t63);
					}
					x20 = t68;
					let t76: R<1> = R([vceqq_u32(x20[0], t4[0])]);
					let mut t77 = Z1;
					let t78: R<1> = R([vandq_u32(t61[0], t76[0])]);
					let t79: R<1> = R([vbicq_u32(t61[0], t76[0])]);
					{
						t77 = R([vbslq_u32(t78[0], x18[0], t77[0])]);
					}
					if any(&t79) {
						let t80: R<1>;
						let t81 = bits(&t79);
						if t81.count_ones() <= 2 {
							let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t83 = [0u32; 8];
							let mut t84 = t81;
							while t84 != 0 {
								let j = t84.trailing_zeros() as usize;
								t84 &= t84 - 1;
								let t85 = i8332c41ad38ee3cd(l, lid0, splat(u32::MAX), x1, t82[j]);
								t83[j] = t85;
							}
							t80 = core::mem::transmute::<[u32; 8], R<1>>(t83);
						} else {
							t80 = iebb0680ba54d1fe5(l, lid0, t79, x1, x20);
						}
						t77 = R([vbslq_u32(t79[0], t80[0], t77[0])]);
					}
					x21 = t77;
					let t86: R<1> = R([vcgtq_u32(x21[0], x18[0])]);
					let mut t87 = Z1;
					let t88: R<1> = R([vandq_u32(t61[0], t86[0])]);
					let t89: R<1> = R([vbicq_u32(t61[0], t86[0])]);
					{
						t87 = R([vbslq_u32(t88[0], x21[0], t87[0])]);
					}
					{
						t87 = R([vbslq_u32(t89[0], x18[0], t87[0])]);
					}
					let t90: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t87[0])]);
					(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t61[0], t90[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
				}
				let t91: R<1> = R([vbicq_u32(t52[0], t60[0])]);
				{
					let t92: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], x18[0])]);
					(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t91[0], t92[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
					let t93: R<2>;
					let t94 = bits(&t91);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 16];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
							let t98: u64 = t97 as u64;
							t95[j] = t98 as u32;
							t95[8 + j] = (t98 >> 32) as u32;
						}
						t93 = core::mem::transmute::<[u32; 16], R<2>>(t95);
					} else {
						let t99 = i33c18fc931fb820f(l, lid0, t91, x1, 26u32);
						t93 = splat64(t99 as u64);
					}
					let t100 = ne64(x16, t93);
					let t101: R<1> = R([vandq_u32(t91[0], t100[0])]);
					{
						let t102 = splat(1u32);
						let t103: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0], t102[0])]);
						(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t101[0], t103[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
						let t104: R<1>;
						let t105 = bits(&t101);
						if t105.count_ones() <= 2 {
							let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
							let t107 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
							let mut t108 = [0u32; 8];
							let mut t109 = t105;
							while t109 != 0 {
								let j = t109.trailing_zeros() as usize;
								t109 &= t109 - 1;
								let t110 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t106[8 + j] as u64) << 32 | t106[j] as u64) as i64, t107[j]);
								t108[j] = t110;
							}
							t104 = core::mem::transmute::<[u32; 8], R<1>>(t108);
						} else {
							let t111 = splat64(x1 as usize as u64);
							t104 = if1a36b5535dd44a3(l, lid0, t101, t111, x17, x18);
						}
						let t112: R<1> = R([vceqq_u32(t104[0], t4[0])]);
						let t113: R<1> = R([vandq_u32(t101[0], t112[0])]);
						{
							let t114: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t102[0])]);
							(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t113[0], t114[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
						}
					}
				}
			}
		}
		let t115: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t116 = idbb6018b887d2e5d(l, lid0, t115, x12.as_mut_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t115[0], t116[0], x13[0])]);
	}
	let mut t117 = splat(if x4 == 2u32 { u32::MAX } else { 0 });
	if (((x4) == (2u32))) {
		let t118 = splat64(x1 as usize as u64);
		let t119 = ie9dee7158312ecf0(l, lid0, live, t118, x5, 20u32);
		t117 = R([vcneq_u32(t119[0], t0[0])]);
	}
	let t120: R<1> = R([vandq_u32(live[0], t117[0])]);
	{
		let t121 = x11;
		x11 = R([vsubq_u32(x11[0], t120[0])]);
		let t122: R<1>;
		let t123 = bits(&t120);
		if t123.count_ones() <= 2 {
			let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t125 = [0u32; 8];
			let mut t126 = t123;
			while t126 != 0 {
				let j = t126.trailing_zeros() as usize;
				t126 &= t126 - 1;
				let t127 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t124[j], 16u32);
				t125[j] = t127;
			}
			t122 = core::mem::transmute::<[u32; 8], R<1>>(t125);
		} else {
			let t128 = splat64(x1 as usize as u64);
			t122 = ie9dee7158312ecf0(l, lid0, t120, t128, x5, 16u32);
		}
		let t129: R<1>;
		let t130 = bits(&t120);
		if t130.count_ones() <= 2 {
			let t131 = core::mem::transmute::<R<1>, [u32; 8]>(t122);
			let mut t132 = [0u32; 8];
			let mut t133 = t130;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				let t134 = idcf82539536700f9(l, lid0, splat(u32::MAX), t131[j]);
				t132[j] = t134;
			}
			t129 = core::mem::transmute::<[u32; 8], R<1>>(t132);
		} else {
			t129 = i2b891e2335a1efd6(l, lid0, t120, t122);
		}
		let t135: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t129[0])]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t120[0], t135[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		let t136 = splat(1u32);
		let t137: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t136[0])]);
		(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t120[0], t137[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
		let t138: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0], t136[0])]);
		(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t120[0], t138[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
	}
	res = x11;
	return res;
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da309614d7326d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dcd8fe2aa850743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i46ba30499d95dd4a(l, lid0, live, x0, t10);
	return res;
}

/// `wv_run_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e29f629d2eac99f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie8a6bfc112ec349b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = Z1;
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x3 = t3;
		x4 = id3e7b7f17c9d8a5e(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 120);
			let t10: R<2>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t17 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
			} else {
				t10 = i47e8eb63fcaf4db5(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 120);
			let t22: R<1> = R([x4[0]]);
			let t23 = t21 + cat_w(t22, Z1);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25: R<1> = R([vcneq_u32(x7[0], t3[0])]);
				t24 = R([vandq_u32(t24[0], t25[0])]);
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27: R<1> = R([vsubq_u32(x7[0], t26[0])]);
				let t28 = ie082d0ead2bd6fb2(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29: R<1> = R([vandq_u32(t24[0], t28[0])]);
				{
					let t30 = x5;
					x5 = R([vsubq_u32(x5[0], t29[0])]);
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 120);
					let t34: R<1> = R([vsubq_u32(x7[0], t26[0])]);
					let t35 = splat(4u32);
					let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
					let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
					let t38: R<1> = R([t37[0]]);
					let t39 = t33 + cat_w(t38, Z1);
					x7 = lda_u32(t39, t31);
				}
			}
			res = R([vbslq_u32(live[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_passes_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e2bad619e76a466(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iff28c07ef302c81e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iff28c07ef302c81e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_col_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e345e2bc00b7dd2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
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
		let mut t5 = [0u32; 16];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[8 + j] = (t8 >> 32) as u32;
		}
		t3 = core::mem::transmute::<[u32; 16], R<2>>(t5);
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

/// `phase_ixhash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e40c1fd8bb51811(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 312);
	let t7: R<1> = R([vcgeq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i72ab192a562ec65d(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = R([vbslq_u32(t8[0], t10[0], t9[0])]);
	}
	let mut t16 = Z2;
	let t17: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t19 = splat64(0u64);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 312);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..1 { vst1q_u32(t22x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(8 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<1> = R([vld1q_u32(t22x.as_ptr().add(0))]);
		let t24: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t25: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t30: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t34: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = i9b379f983897f05c(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t43[r], t16[r])));
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
	let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([t50[0]]);
	let t52 = t46 + cat_w(t51, Z1);
	sta_u64(t52, live, t16);
}

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e669210fcfff2be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = i122bc9dbc10b6882(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `killed_above`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e6e2dc1079fe8ee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = i23de7ee9987d4a24(l, lid0, live, x0, x1, x3);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(x4);
			let t6: R<1> = R([vcltq_u32(t5[0], x1[0])]);
			t4 = R([vandq_u32(t4[0], t6[0])]);
			if !any(&t4) { break; }
			let t7 = ic8cb599f3538252b(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t11 = x4;
			x4 = x4.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_map_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eb34e55893f8a91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `order_rank_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ebe18e566b968cc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i3bc1f18c01000776(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(t12);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `delta_batch_out_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ef39435bbf68aee(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = arg1.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<1>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 8];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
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

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f036dd376d92b34(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i0dbf0ffad259971c(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `fx_inputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f502b1cead83b08(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 <= 1u32;
	if !t0 {
		t0 = a1 == 2u32;
	}
	res = t0;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5086f597907bbb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia285a6ebcf65d0a0(l, lid0, live, x0, x1);
	}
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fa6862af16d3223(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 192);
	let t5 = i8606449c724b172b(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t14 = i509417f24d424a76(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 192);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 16], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = i8662c43f4e55a1aa(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 192);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i8606449c724b172b(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `clif_t_hop`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fb3a5771bc99bc8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vaddq_u32(x2[0], x3[0])]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	let t3 = i1ffe33dbef75b232(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = idac1e0f63776b4cc(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 1) as *mut R<1>));
	let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	res = i1ffe33dbef75b232(l, lid0, live, t5, t6);
	return res;
}

/// `wv_xhash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fc91cf227700762(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x11 = Z1;
	let mut x13 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x11 = R([veorq_u32(t0[0], x10[0])]);
	x12 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x12);
		let t3: R<1> = R([vcltq_u32(t2[0], x9[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat(x12);
		x13 = i67dfe73aa4c89e44(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t4);
		let t5: R<1> = R([x13[0]]);
		let t6: R<1> = R([veorq_u32(x11[0], t5[0])]);
		let t7 = splat(2246822519u32);
		let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
		x11 = R([vbslq_u32(t1[0], t8[0], x11[0])]);
		let t9 = shr64(x13, 32u64 as u32);
		let t10: R<1> = R([t9[0]]);
		let t11: R<1> = R([veorq_u32(x11[0], t10[0])]);
		let t12 = splat(3266489917u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		x11 = R([vbslq_u32(t1[0], t13[0], x11[0])]);
		let t14: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t16: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x11[0], t16[0])]);
	return res;
}

/// `ukl_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ffe33dbef75b232(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x1[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x0[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `ch_reads_none`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2010b12be95456c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i33c18fc931fb820f(l, lid0, live, x0, 26u32);
	let mut t1: bool = x1 == t0;
	if !t1 {
		let t2 = i33c18fc931fb820f(l, lid0, live, x0, 27u32);
		t1 = x1 == t2;
	}
	res = t1;
	return res;
}

/// `wv_xany`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2010bee553c06067(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let mut x5 = [[0u8; 208]; 8];
	let [mut x3, mut x4, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x3 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i5eb6b67aede8ef98(l, lid0, live, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, live);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			let t34 = splat(x2);
			t27 = i4761ca19c80b7dfd(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t36[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t36[0])]);
		}
		if any(&live) {
			let t38 = i976df35c8c9cb292(l, lid0, live, x0b, x0i, x1, x3, x4);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t39[j] != 0 { core::ptr::copy(((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x6 = i2b3b70dd274c23c8(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x6[0], t6[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let t42 = id9c9a6fc00b97881(l, lid0, t40, x0b, x0i, x1, x3, x4, x6);
				let t43: R<1> = R([vandq_u32(t40[0], t42[0])]);
				{
					let t44 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t43[0], t44[0], res[0])]);
					live = R([vbicq_u32(live[0], t43[0])]);
				}
				let t45: R<1> = R([vandq_u32(t40[0], live[0])]);
				x6 = i2b3b70dd274c23c8(l, lid0, t45, x5.as_mut_ptr() as *const u8, 0u32);
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t46[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2017b546165546a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x6 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	x7 = i6c26bb9a131a7cc4(l, lid0, live, x0, x6, x4);
	let t1 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	let t2 = i094ffa6fb960e195(l, lid0, live, t1);
	if !(t2) {
		res = splat(4294967295u32);
		return res;
	}
	let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	if ((t3) == (8u32)) {
		res = splat(4294967294u32);
		return res;
	}
	let t4 = ibd14fec1350702d3(l, lid0, live, x0, x7);
	let mut t5: bool = t4;
	if t5 {
		let t6 = if14f6669d904bb9c(l, lid0, live, x0, x6);
		t5 = t6 != 0u32;
	}
	if t5 {
		let t7 = i45f0b33370fd0a0b(l, lid0, live, x0, x7);
		x9 = i0eef5517b0747716(l, lid0, live, x1, t7.wrapping_sub(1u32).wrapping_add(0u32));
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vceqq_u32(x9[0], t8[0])]);
		let t10: R<1> = R([vbicq_u32(live[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12: R<1>;
			let t13 = bits(&t10);
			if t13.count_ones() <= 2 {
				let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t15 = [0u32; 8];
				let mut t16 = t13;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t14[j], 4u32);
					t15[j] = t17;
				}
				t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
			} else {
				let t18 = splat64(x1 as usize as u64);
				t12 = i5fc9e3d704c246fd(l, lid0, t10, t18, x9, 4u32);
			}
			let t19: R<1> = R([vceqq_u32(t12[0], t8[0])]);
			t11 = R([vbslq_u32(t10[0], t19[0], t11[0])]);
		}
		let t20: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t21 = splat(4294967293u32);
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22: R<1>;
			let t23 = bits(&live);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t25 = [0u32; 8];
				let mut t26 = t23;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t24[j], 4u32);
					t25[j] = t27;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				let t28 = splat64(x1 as usize as u64);
				t22 = i5fc9e3d704c246fd(l, lid0, live, t28, x9, 4u32);
			}
			x8 = t22;
			let t29: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
			let t30 = splat(x5);
			let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
			let mut t32 = Z1;
			let t33: R<1> = R([vandq_u32(live[0], t31[0])]);
			let t34: R<1> = R([vbicq_u32(live[0], t31[0])]);
			{
				let t35: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
				t32 = R([vbslq_u32(t33[0], t35[0], t32[0])]);
			}
			{
				t32 = R([vbslq_u32(t34[0], t8[0], t32[0])]);
			}
			res = R([vbslq_u32(live[0], t32[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t36 = splat(4294967295u32);
		x10 = t36;
		let t37: R<1>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let mut t39 = [0u32; 8];
			let mut t40 = t38;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x0, x6);
				t39[j] = t41;
			}
			t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
		} else {
			let t42 = if14f6669d904bb9c(l, lid0, live, x0, x6);
			t37 = splat(t42);
		}
		let t43 = Z1;
		let t44: R<1> = R([vceqq_u32(t37[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
		if any(&t45) {
			let t46: R<1>;
			let t47 = bits(&t45);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 8];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, x6);
					t48[j] = t50;
				}
				t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
			} else {
				let t51 = iee1d838fefbc5380(l, lid0, t45, x0, x6);
				t46 = splat(t51);
			}
			let t52 = splat(44u32);
			let t53: R<1> = R([vaddq_u32(t46[0], t52[0])]);
			let t54 = ix_on(t45, t53);
			let t55 = ld_u32(x0 as *const u8, t54, 1);
			x8 = R([vbslq_u32(t45[0], t55[0], x8[0])]);
		}
		let t56: R<1> = R([vbicq_u32(live[0], t44[0])]);
		if any(&t56) {
			let t57: R<1>;
			let t58 = bits(&t56);
			if t58.count_ones() <= 2 {
				let mut t59 = [0u32; 8];
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, x7);
					t59[j] = t61;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t59);
			} else {
				let t62 = i45f0b33370fd0a0b(l, lid0, t56, x0, x7);
				t57 = splat(t62);
			}
			let t63: R<1>;
			let t64 = bits(&t56);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
				let mut t66 = [0u32; 8];
				let mut t67 = t64;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t65[j]);
					t66[j] = vgetq_lane_u32::<0>(t68[0]);
				}
				t63 = core::mem::transmute::<[u32; 8], R<1>>(t66);
			} else {
				let t69 = splat64(x1 as usize as u64);
				t63 = id5731f759ce68c43(l, lid0, t56, t69, t57);
			}
			x10 = R([vbslq_u32(t56[0], t63[0], x10[0])]);
			let t70: R<1> = R([vceqq_u32(x10[0], t36[0])]);
			let t71: R<1> = R([vbicq_u32(t56[0], t70[0])]);
			let mut t72: R<1> = t70;
			if any(&t71) {
				let t73: R<1>;
				let t74 = bits(&t71);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut t76 = [0u32; 8];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t75[j], 4u32);
						t76[j] = t78;
					}
					t73 = core::mem::transmute::<[u32; 8], R<1>>(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = i5fc9e3d704c246fd(l, lid0, t71, t79, x10, 4u32);
				}
				let t80: R<1> = R([vceqq_u32(t73[0], t36[0])]);
				t72 = R([vbslq_u32(t71[0], t80[0], t72[0])]);
			}
			let t81: R<1> = R([vandq_u32(t56[0], t72[0])]);
			{
				let t82 = splat(4294967293u32);
				res = R([vbslq_u32(t81[0], t82[0], res[0])]);
				live = R([vbicq_u32(live[0], t81[0])]);
			}
			let t83: R<1> = R([vandq_u32(t56[0], live[0])]);
			if any(&t83) {
				let t84: R<1>;
				let t85 = bits(&t83);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut t87 = [0u32; 8];
					let mut t88 = t85;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t86[j], 4u32);
						t87[j] = t89;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t87);
				} else {
					let t90 = splat64(x1 as usize as u64);
					t84 = i5fc9e3d704c246fd(l, lid0, t83, t90, x10, 4u32);
				}
				x8 = R([vbslq_u32(t83[0], t84[0], x8[0])]);
			}
		}
		if any(&live) {
			let t91: R<1> = R([vceqq_u32(x8[0], t36[0])]);
			let t92: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
			let t93 = splat(x5);
			let t94: R<1> = R([vcneq_u32(t92[0], t93[0])]);
			let t95: R<1> = R([vorrq_u32(t91[0], t94[0])]);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			{
				res = R([vbslq_u32(t96[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t96[0])]);
			}
			if any(&live) {
				let t97: R<1> = R([vcneq_u32(x10[0], t36[0])]);
				let t98: R<1> = R([vandq_u32(live[0], t97[0])]);
				let mut t99: R<1> = t97;
				if any(&t98) {
					let t100: R<1>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let mut t102 = [0u32; 8];
						let mut t103 = t101;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, x7);
							t102[j] = if t104 { u32::MAX } else { 0 };
						}
						t100 = core::mem::transmute::<[u32; 8], R<1>>(t102);
					} else {
						let t105 = if0ed75b927b07bcc(l, lid0, t98, x0, x7);
						t100 = splat(if t105 { u32::MAX } else { 0 });
					}
					t99 = R([vbslq_u32(t98[0], t100[0], t99[0])]);
				}
				let t106: R<1> = R([vandq_u32(live[0], t99[0])]);
				if any(&t106) {
					let t107: R<1>;
					let t108 = bits(&t106);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t110 = [0u32; 8];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t109[j], 7u32);
							t110[j] = t112;
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
					} else {
						let t113 = splat64(x1 as usize as u64);
						t107 = i5fc9e3d704c246fd(l, lid0, t106, t113, x10, 7u32);
					}
					x11 = t107;
					let t114: R<1> = R([vceqq_u32(x11[0], t36[0])]);
					let mut t115 = Z1;
					let t116: R<1> = R([vandq_u32(t106[0], t114[0])]);
					let t117: R<1> = R([vbicq_u32(t106[0], t114[0])]);
					{
						t115 = R([vbslq_u32(t116[0], t36[0], t115[0])]);
					}
					if any(&t117) {
						let t118: R<1>;
						let t119 = bits(&t117);
						if t119.count_ones() <= 2 {
							let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
							let mut t121 = [0u32; 8];
							let mut t122 = t119;
							while t122 != 0 {
								let j = t122.trailing_zeros() as usize;
								t122 &= t122 - 1;
								let t123 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t120[j], 4u32);
								t121[j] = t123;
							}
							t118 = core::mem::transmute::<[u32; 8], R<1>>(t121);
						} else {
							let t124 = splat64(x1 as usize as u64);
							t118 = i5fc9e3d704c246fd(l, lid0, t117, t124, x11, 4u32);
						}
						t115 = R([vbslq_u32(t117[0], t118[0], t115[0])]);
					}
					x12 = t115;
					let t125: R<1> = R([vceqq_u32(x12[0], t36[0])]);
					let t126: R<1> = R([vshlq_u32(x12[0], vdupq_n_s32(-3))]);
					let t127 = splat(x5);
					let t128: R<1> = R([vcneq_u32(t126[0], t127[0])]);
					let t129: R<1> = R([vorrq_u32(t125[0], t128[0])]);
					let t130: R<1> = R([vandq_u32(t106[0], t129[0])]);
					{
						let t131 = splat(4294967292u32);
						res = R([vbslq_u32(t130[0], t131[0], res[0])]);
						live = R([vbicq_u32(live[0], t130[0])]);
					}
				}
				if any(&live) {
					let t132: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
					res = R([vbslq_u32(live[0], t132[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20286234fd402273(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = ia093cc804de6ba16(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = if32cc50cc3789836(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20314e11e3ac2a15(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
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
		res = i9b105ead89b217ab(l, lid0, 92u32, x2);
		return res;
	}
	let t8 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x6 = (a1.wrapping_add((t8 as u64) as usize) as *const u8).read_unaligned() as u32;
	let t9: u32 = match x6 { 34u32 => 0u32, 92u32 => 1u32, 110u32 => 2u32, 116u32 => 3u32, 114u32 => 4u32, 117u32 => 5u32, _ => 6u32 };
	't10: {
		if t9 <= 0u32 {
			res = i9b105ead89b217ab(l, lid0, 34u32, x2);
			return res;
		}
		if t9 <= 1u32 {
			res = i9b105ead89b217ab(l, lid0, 92u32, x2);
			return res;
		}
		if t9 <= 2u32 {
			res = i9b105ead89b217ab(l, lid0, 10u32, x2);
			return res;
		}
		if t9 <= 3u32 {
			res = i9b105ead89b217ab(l, lid0, 9u32, x2);
			return res;
		}
		if t9 <= 4u32 {
			res = i9b105ead89b217ab(l, lid0, 13u32, x2);
			return res;
		}
		if t9 <= 5u32 {
			x7 = i7e8ff1caf6def2b8(l, lid0, x0, x1);
			let t11: u32;
			if ((x7) == (4294967295u32)) {
				t11 = 4294967295u32;
			} else {
				t11 = i9b105ead89b217ab(l, lid0, x7, x2);
			}
			res = t11;
			return res;
		}
		if t9 <= 6u32 {
			let t12 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_sub(1u32));
			res = i9b105ead89b217ab(l, lid0, 92u32, x2);
			return res;
		}
	}
	res
}

/// `wv_mix`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2051413a3e6cf3cc(l: &Launch, lid0: u32, k: R<1>, mut x0: u32, x1: i64) -> u32 {
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x1 as u64;
	x0 = (x0 ^ (x2 as u32)).wrapping_mul(2246822519u32);
	res = (x0 ^ (x2.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20aac5d7a28eb9b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = i29557fe04999b2a7(l, lid0, live, x2);
	ia246852991200223(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i53125de833df590d(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		ib34ee0e574e03d83(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5: R<1> = R([vshlq_n_u32::<2>(t4[0])]);
	let t6: R<1> = R([vshrq_n_u32::<30>(t4[0])]);
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i71bb1b75f391f696(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z1);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `po_qmul`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20b42e3bc53d17de(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ge64(splat64(4294967295u64), x0);
	let t1 = ge64(splat64(4294967295u64), x1);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = x0 * x1;
		let t5 = shr64(t4, 16u64 as u32);
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t6 = ge64(x0, x1);
		let mut t7 = Z2;
		let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
		{
			t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x0[r], t7[r])));
		}
		{
			t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], x1[r], t7[r])));
		}
		x2 = t7;
		let t10 = ge64(x0, x1);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], x1[r], t11[r])));
		}
		{
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], x0[r], t11[r])));
		}
		x3 = t11;
		let t14 = shr64(x2, 16u64 as u32);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t17[8 + j] as u64) << 32 | t17[j] as u64, (t18[8 + j] as u64) << 32 | t18[j] as u64);
				let t22: u64 = t21;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			t15 = i10d091c8a05d7d02(l, lid0, live, t14, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20c3911fd564d54f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))))]);
	return res;
}

