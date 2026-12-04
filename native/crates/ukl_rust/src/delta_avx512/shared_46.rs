//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `src_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7d27adc46644449(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let t1 = iota(x5);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), x6[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t3[0], x6[0])]);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), x4[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<1> = R([vld1q_u32(t4x.as_ptr().add(0))]);
	x8 = R([vmulq_u32(t5[0], x4[0])]);
	let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x1 + cat_w(t8, Z1);
	x9 = lda_u32(t9, live);
	let t10: R<1> = R([vsubq_u32(t1[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t10[0])]);
	let t11: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t12: R<1> = R([vcltq_u32(t11[0], x6[0])]);
	let mut t13 = Z1;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		t13 = R([vbslq_u32(t14[0], x3[0], t13[0])]);
	}
	{
		let t16: R<1> = R([vaddq_u32(x7[0], x6[0])]);
		t13 = R([vbslq_u32(t15[0], t16[0], t13[0])]);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t17 = R([vandq_u32(t17[0], t18[0])]);
		if !any(&t17) { break; }
		let mut t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t21: R<1> = R([vandq_u32(t17[0], t20[0])]);
		if any(&t21) {
			t19 = R([vorrq_u32(t19[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t19[0])]);
		if any(&t22) {
			x13 = x12;
			let t23: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t24: R<1> = R([vcltq_u32(t23[0], x4[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x11[0], t25[0])]);
			}
			{
				let t28: R<1> = R([vaddq_u32(x12[0], x4[0])]);
				t25 = R([vbslq_u32(t27[0], t28[0], t25[0])]);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x15[0])]);
				let t34: R<1> = R([vaddq_u32(x2[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x1 + cat_w(t35, Z1);
				let t37 = lda_u32(t36, t29);
				let t38 = i5ebcfb037262e0f8(l, lid0, t29, x0b, x0i, t37, x9);
				let t39: R<1> = R([vandq_u32(t29[0], t38[0])]);
				{
					let t40 = splat(1u32);
					let t41: R<1> = R([vaddq_u32(x15[0], t40[0])]);
					x13 = R([vbslq_u32(t39[0], t41[0], x13[0])]);
				}
				let t42: R<1> = R([vbicq_u32(t29[0], t38[0])]);
				{
					x14 = R([vbslq_u32(t42[0], x15[0], x14[0])]);
				}
			}
			let t43: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t44: R<1> = R([vaddq_u32(x10[0], t43[0])]);
			x10 = R([vbslq_u32(t22[0], t44[0], x10[0])]);
		}
		let t45: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t46: R<1> = R([vaddq_u32(x12[0], x4[0])]);
		x12 = R([vbslq_u32(t45[0], t46[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `cache_order`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7fef533ff36bfe2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i5616f881f1d09f69(l, lid0, live, x0, x1, a0, x2.wrapping_add(80usize));
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7fffb3046c57d9b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 48);
	let t5 = i134db8613b1ab0de(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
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
			let mut t16 = [0u32; 16];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t14 = i80798cef8da89bec(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 48);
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
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
					let mut t39 = [0u32; 16];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t48 = [0u32; 32];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[16 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 32], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = ifcc406ae282bdf4e(l, lid0, t30, t33, t43, t51);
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
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			for j in 0..16 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 48);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i134db8613b1ab0de(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			for j in 0..16 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `runs_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie81b0fde03ec4810(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i1c5d84544a6fd7f4(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = i7de927e637aaac8c(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t44 = [0u32; 16];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t44);
			} else {
				t39 = i7fa74f03bba4ffd6(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t63 = [0u32; 16];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67: R<1> = R([vcltq_u32(t66[0], x10[0])]);
			let t68: R<1> = R([vandq_u32(t67[0], t59[0])]);
			if !any(&t68) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t71[0], t59[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t59[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t59[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 32];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[16 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 32], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t88 = [0u32; 16];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = i18748cbb1bc0f8a0(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t101 = [0u32; 32];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[16 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[16 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 32], R<2>>(t101);
				} else {
					t97 = ib078bf246a262a09(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t110[0]))]);
	let t112: R<1> = R([vandq_u32(live[0], t111[0])]);
	{
		x13 = 0u32;
		let t113: R<1>;
		let t114 = bits(&t112);
		if t114.count_ones() <= 2 {
			let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t116 = [0u32; 16];
			let mut t117 = t114;
			while t117 != 0 {
				let j = t117.trailing_zeros() as usize;
				t117 &= t117 - 1;
				let t118 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
				t116[j] = t118;
			}
			t113 = core::mem::transmute::<[u32; 16], R<1>>(t116);
		} else {
			t113 = i6cd760f636978dbc(l, lid0, t112, x0);
		}
		x14 = t113;
		loop {
			let t119 = splat(x13);
			let t120: R<1> = R([vcltq_u32(t119[0], x14[0])]);
			let t121: R<1> = R([vandq_u32(t120[0], t112[0])]);
			if !any(&t121) { break; }
			let t122: R<2>;
			let t123 = bits(&t112);
			if t123.count_ones() <= 2 {
				let t124 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t126 = [0u32; 32];
				let mut t127 = t123;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t124[16 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j], x13);
					let t129: u64 = t128 as u64;
					t126[j] = t129 as u32;
					t126[16 + j] = (t129 >> 32) as u32;
				}
				t122 = core::mem::transmute::<[u32; 32], R<2>>(t126);
			} else {
				let t130 = splat(x13);
				t122 = ida10d64194e4ab8c(l, lid0, t112, x0, x1, t130);
			}
			x15 = t122;
			let t131 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t132 = lda_u8(t131, t112);
			let t133 = splat(1u32);
			x16 = R([vceqq_u32(t132[0], t133[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t134 = Z1;
			let t135: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t136: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t137: R<1> = R([x17[0]]);
				t134 = R([vbslq_u32(t135[0], t137[0], t134[0])]);
			}
			{
				let t138: R<1> = R([x15[0]]);
				let t139 = splat(2147483648u32);
				let t140: R<1> = R([veorq_u32(t138[0], t139[0])]);
				t134 = R([vbslq_u32(t136[0], t140[0], t134[0])]);
			}
			x18 = t134;
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t143: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t144 = shr64(x17, 32u64 as u32);
				let t145: R<1> = R([t144[0]]);
				t141 = R([vbslq_u32(t142[0], t145[0], t141[0])]);
			}
			{
				let t146 = Z1;
				t141 = R([vbslq_u32(t143[0], t146[0], t141[0])]);
			}
			x19 = t141;
			let t147 = x0 + splat64(776u64);
			x20 = t147 + splat64(16u32.wrapping_mul(x13) as u64);
			let t148 = addrs_w(x20, t112);
			let t149: R<1>;
			let t150 = bits(&t112);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 32]>(x20);
				let mut t152 = [0u32; 16];
				let mut t153 = t150;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t151[16 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8);
					t152[j] = t154;
				}
				t149 = core::mem::transmute::<[u32; 16], R<1>>(t152);
			} else {
				t149 = i37864869d0862691(l, lid0, t112, x20);
			}
			let t155: R<1> = R([vcltq_u32(x18[0], t149[0])]);
			let t156: R<1> = R([vandq_u32(t112[0], t155[0])]);
			{
				let t157 = icdbd8537707d5465(l, lid0, t156, x20, x18);
			}
			let t158 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t159: [usize; 16] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t160: R<1>;
			let t161 = bits(&t112);
			if t161.count_ones() <= 2 {
				let t162 = core::mem::transmute::<R<2>, [u32; 32]>(t158);
				let mut t163 = [0u32; 16];
				let mut t164 = t161;
				while t164 != 0 {
					let j = t164.trailing_zeros() as usize;
					t164 &= t164 - 1;
					let t165 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t162[16 + j] as u64) << 32 | t162[j] as u64) as u64 as usize as *const u8);
					t163[j] = t165;
				}
				t160 = core::mem::transmute::<[u32; 16], R<1>>(t163);
			} else {
				t160 = i37864869d0862691(l, lid0, t112, t158);
			}
			let t166: R<1> = R([vcgtq_u32(x18[0], t160[0])]);
			let t167: R<1> = R([vandq_u32(t112[0], t166[0])]);
			{
				let t168 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t169: [usize; 16] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t170 = if5155aa0a9a14fc5(l, lid0, t167, t168, x18);
			}
			let t171 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t172: [usize; 16] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t173: R<1>;
			let t174 = bits(&t112);
			if t174.count_ones() <= 2 {
				let t175 = core::mem::transmute::<R<2>, [u32; 32]>(t171);
				let mut t176 = [0u32; 16];
				let mut t177 = t174;
				while t177 != 0 {
					let j = t177.trailing_zeros() as usize;
					t177 &= t177 - 1;
					let t178 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t175[16 + j] as u64) << 32 | t175[j] as u64) as u64 as usize as *const u8);
					t176[j] = t178;
				}
				t173 = core::mem::transmute::<[u32; 16], R<1>>(t176);
			} else {
				t173 = i37864869d0862691(l, lid0, t112, t171);
			}
			let t179: R<1> = R([vcltq_u32(x19[0], t173[0])]);
			let t180: R<1> = R([vandq_u32(t112[0], t179[0])]);
			{
				let t181 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t182: [usize; 16] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t183 = icdbd8537707d5465(l, lid0, t180, t181, x19);
			}
			let t184 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t185: [usize; 16] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t186: R<1>;
			let t187 = bits(&t112);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 32]>(t184);
				let mut t189 = [0u32; 16];
				let mut t190 = t187;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t188[16 + j] as u64) << 32 | t188[j] as u64) as u64 as usize as *const u8);
					t189[j] = t191;
				}
				t186 = core::mem::transmute::<[u32; 16], R<1>>(t189);
			} else {
				t186 = i37864869d0862691(l, lid0, t112, t184);
			}
			let t192: R<1> = R([vcgtq_u32(x19[0], t186[0])]);
			let t193: R<1> = R([vandq_u32(t112[0], t192[0])]);
			{
				let t194 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t195: [usize; 16] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t196 = if5155aa0a9a14fc5(l, lid0, t193, t194, x19);
			}
			let t197 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t198 = if3dd915c981a8c52(l, lid0, live, x0);
	let t199: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t200: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t201 = cat_w(t199, t200);
	let t202 = t198 + t201;
	x21 = i0ea53484ad1218db(l, lid0, live, t202, x2);
	let t203: R<1> = R([vceqq_u32(x21[0], t110[0])]);
	let t204: R<1> = R([vcneq_u32(x2[0], t110[0])]);
	let t205: R<1> = R([vandq_u32(t203[0], t204[0])]);
	let mut t206 = Z1;
	let t207: R<1> = R([vandq_u32(live[0], t205[0])]);
	let t208: R<1> = R([vbicq_u32(live[0], t205[0])]);
	{
		let t209 = splat(1i32 as u32);
		t206 = R([vbslq_u32(t207[0], t209[0], t206[0])]);
	}
	{
		t206 = R([vbslq_u32(t208[0], t110[0], t206[0])]);
	}
	let t210: R<1> = R([vcneq_u32(x21[0], t110[0])]);
	let t211: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t212: R<1> = R([vceqq_u32(t211[0], t110[0])]);
	let t213: R<1> = R([vandq_u32(t210[0], t212[0])]);
	let mut t214 = Z1;
	let t215: R<1> = R([vandq_u32(live[0], t213[0])]);
	let t216: R<1> = R([vbicq_u32(live[0], t213[0])]);
	{
		let t217 = splat(1i32 as u32);
		t214 = R([vbslq_u32(t215[0], t217[0], t214[0])]);
	}
	{
		t214 = R([vbslq_u32(t216[0], t110[0], t214[0])]);
	}
	x22 = R([vsubq_u32(t206[0], t214[0])]);
	let t218: R<1> = R([vcneq_u32(x22[0], t110[0])]);
	let t219: R<1> = R([vandq_u32(live[0], t218[0])]);
	{
		let t220 = x0 + splat64(644u64);
		let t221 = i0ea53484ad1218db(l, lid0, t219, t220, x22);
	}
	let t222 = sx64(x2);
	x23 = x3 * t222;
	let t223 = x0 + splat64(636u64);
	let t224: R<1> = R([x23[0]]);
	x24 = i0ea53484ad1218db(l, lid0, live, t223, t224);
	let t225: R<1> = R([x23[0]]);
	let t226: R<1> = R([vaddq_u32(x24[0], t225[0])]);
	let t227: R<1> = R([vcltq_u32(t226[0], x24[0])]);
	let mut t228 = Z1;
	let t229: R<1> = R([vandq_u32(live[0], t227[0])]);
	let t230: R<1> = R([vbicq_u32(live[0], t227[0])]);
	{
		let t231 = splat(1u32);
		t228 = R([vbslq_u32(t229[0], t231[0], t228[0])]);
	}
	{
		let t232 = Z1;
		t228 = R([vbslq_u32(t230[0], t232[0], t228[0])]);
	}
	x25 = t228;
	let t233 = x0 + splat64(640u64);
	let t234 = shr64(x23, 32u64 as u32);
	let t235: R<1> = R([t234[0]]);
	let t236: R<1> = R([vaddq_u32(t235[0], x25[0])]);
	let t237 = i0ea53484ad1218db(l, lid0, live, t233, t236);
}

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie82998d9b2da8f8a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x1 < x2;
	if t0 {
		t0 = ((x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as i32) == 43i32;
	}
	if t0 {
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		res = 4294967295u32;
		return res;
	}
	x3 = 0u64;
	't2: loop {
		if !(x1 < x2) { break; }
		x4 = (x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t3: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t3 = x4.wrapping_sub(48u32);
		} else {
			let t4: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t4 = (x4 | 32u32).wrapping_sub(97u32).wrapping_add(10u32);
			} else {
				t4 = 16u32;
			}
			t3 = t4;
		}
		x5 = t3;
		if ((x5) == (16u32)) {
			res = 4294967295u32;
			return res;
		}
		x3 = x3.wrapping_mul(16u64).wrapping_add(x5 as u64);
		if ((x3) > (4294967295u64)) {
			res = 4294967295u32;
			return res;
		}
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	res = x3 as u32;
	return res;
}

/// `sk_group_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8480308cbf9ff7b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x13 = Z2;
	let mut live = splat(u32::MAX);
	x9 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x3, x4);
	if ((x9) == (0u32)) {
		return;
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) != (3u64)) {
		if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
		} else {
			let t0 = iota(x6);
			let t1 = Z1;
			let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			if any(&t3) {
				i287b9d592fbc7297(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		return;
	}
	x10 = (x0 as *const u64).read_unaligned();
	let t4: u32;
	if ((x10) < (((x9) as u64))) {
		t4 = x10 as u32;
	} else {
		t4 = x9;
	}
	x11 = t4;
	x12 = x6;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		if !all(&t7) { break; }
		let t8 = splat64(x3 as usize as u64);
		let t9 = splat(x4);
		let t10 = splat(1u32);
		let t11 = ic3bf9e2590c16834(l, lid0, splat(u32::MAX), t8, t9, t5, t10);
		let t12: R<1> = R([t11[0]]);
		let t13 = splat64(x1 as usize as u64);
		let t14 = splat(x2);
		let t15 = splat(x5);
		let t16 = if5bd2c2d1f477fb0(l, lid0, splat(u32::MAX), t13, t14, t12, t15);
		x13 = i2359ab7ea0ed9f54(l, lid0, splat(u32::MAX), t16);
		let t17 = ie2ce9d5c0b08a4d6(l, lid0, splat(u32::MAX), x13);
		let t18 = i8fa391c66739d81b(l, lid0, splat(u32::MAX), x13);
		let t19: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t18[0])))]);
		i78d3567123ae05ac(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t17, t19);
		let t20 = i5aa00a19c3fbfef0(l, lid0, splat(u32::MAX), x13);
		let t21 = ie4bbd2ef4cb219d2(l, lid0, splat(u32::MAX), x13);
		let t22 = if322c36acae7367f(l, lid0, splat(u32::MAX), t20, t21);
		ic6cf0ad741cf116b(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t22);
		x12 = x12.wrapping_add(x7);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x12);
		let t25 = splat(x11);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27: R<2>;
		let t28 = bits(&t23);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 32];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t29[j] = vgetq_lane_u32::<0>(t31[0]);
				t29[16 + j] = vgetq_lane_u32::<0>(t31[1]);
			}
			t27 = core::mem::transmute::<[u32; 32], R<2>>(t29);
		} else {
			let t32 = splat64(x3 as usize as u64);
			let t33 = splat(x4);
			let t34 = splat(1u32);
			t27 = ic3bf9e2590c16834(l, lid0, t23, t32, t33, t24, t34);
		}
		let t35: R<1> = R([t27[0]]);
		let t36 = splat64(x1 as usize as u64);
		let t37 = splat(x2);
		let t38 = splat(x5);
		let t39 = if5bd2c2d1f477fb0(l, lid0, t23, t36, t37, t35, t38);
		let t40: R<2>;
		let t41 = bits(&t23);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
			let mut t43 = [0u32; 32];
			let mut t44 = t41;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i39a4a961c3a90a2e(l, lid0, splat(u32::MAX), ((t42[16 + j] as u64) << 32 | t42[j] as u64) as i64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[16 + j] = (t46 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 32], R<2>>(t43);
		} else {
			t40 = i2359ab7ea0ed9f54(l, lid0, t23, t39);
		}
		x13 = t40;
		let t47: R<1>;
		let t48 = bits(&t23);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
			let mut t50 = [0u32; 16];
			let mut t51 = t48;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i55fab4fe745dd830(l, lid0, splat(u32::MAX), (t49[16 + j] as u64) << 32 | t49[j] as u64);
				t50[j] = t52;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t50);
		} else {
			t47 = ie2ce9d5c0b08a4d6(l, lid0, t23, x13);
		}
		let t53: R<1>;
		let t54 = bits(&t23);
		if t54.count_ones() <= 2 {
			let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
			let mut t56 = [0u32; 16];
			let mut t57 = t54;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i9ef947b75eb11bf3(l, lid0, splat(u32::MAX), (t55[16 + j] as u64) << 32 | t55[j] as u64);
				t56[j] = t58 as u32;
			}
			t53 = core::mem::transmute::<[u32; 16], R<1>>(t56);
		} else {
			t53 = i8fa391c66739d81b(l, lid0, t23, x13);
		}
		let t59: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t53[0])))]);
		i78d3567123ae05ac(l, lid0, t23, x0.wrapping_add(336usize), t47, t59);
		let t60: R<1>;
		let t61 = bits(&t23);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
			let mut t63 = [0u32; 16];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i3baf8410a39a5cfd(l, lid0, splat(u32::MAX), (t62[16 + j] as u64) << 32 | t62[j] as u64);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
		} else {
			t60 = i5aa00a19c3fbfef0(l, lid0, t23, x13);
		}
		let t66: R<1>;
		let t67 = bits(&t23);
		if t67.count_ones() <= 2 {
			let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
			let mut t69 = [0u32; 16];
			let mut t70 = t67;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i1b82f67f19904546(l, lid0, splat(u32::MAX), (t68[16 + j] as u64) << 32 | t68[j] as u64);
				t69[j] = t71;
			}
			t66 = core::mem::transmute::<[u32; 16], R<1>>(t69);
		} else {
			t66 = ie4bbd2ef4cb219d2(l, lid0, t23, x13);
		}
		let t72: R<1>;
		let t73 = bits(&t23);
		if t73.count_ones() <= 2 {
			let t74 = core::mem::transmute::<R<1>, [u32; 16]>(t60);
			let t75 = core::mem::transmute::<R<1>, [u32; 16]>(t66);
			let mut t76 = [0u32; 16];
			let mut t77 = t73;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = i02c133942fbd0384(l, lid0, splat(u32::MAX), t74[j], t75[j]);
				t76[j] = t78;
			}
			t72 = core::mem::transmute::<[u32; 16], R<1>>(t76);
		} else {
			t72 = if322c36acae7367f(l, lid0, t23, t60, t66);
		}
		ic6cf0ad741cf116b(l, lid0, t23, x0.wrapping_add(51536usize), t72);
		let t79: R<1> = R([vandq_u32(t23[0], live[0])]);
		x12 = x12.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t80 = iota(x6);
		let t81 = Z1;
		let t82: R<1> = R([vceqq_u32(t80[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		{
			if any(&t83) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t84 = iota(x14);
			let t85 = splat(256u32);
			let t86: R<1> = R([vcltq_u32(t84[0], t85[0])]);
			if !all(&t86) { break; }
			let t87 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t88: R<1> = R(core::array::from_fn(|r| vldw_u8((t87 as *const u8).add(16 * r))));
			let t89 = splat(32u32);
			let t90: R<1> = R([vcleq_u32(t88[0], t89[0])]);
			if any(&t90) {
				let t91 = i4fcc8480e509d425(l, lid0, t90, x0, t84);
				let t92 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t90) {
					stjf_u8(t91, |j| (t92 as *mut u8).add(j));
				} else {
					stj_u8(t90, t91, |j| (t92 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t93 = live;
		loop {
			let t94 = iota(x14);
			let t95 = splat(256u32);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			t93 = R([vandq_u32(t93[0], t96[0])]);
			if !any(&t93) { break; }
			let t97 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t98: R<1>;
			if all(&t93) {
				t98 = R(core::array::from_fn(|r| vldw_u8((t97 as *const u8).add(16 * r))));
			} else {
				let t99 = ix_on(t93, t94);
				t98 = ld_u8(x0.wrapping_add(80usize) as *const u8, t99, 1);
			}
			let t100 = splat(32u32);
			let t101: R<1> = R([vcleq_u32(t98[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t93[0], t101[0])]);
			if any(&t102) {
				let t103 = i4fcc8480e509d425(l, lid0, t102, x0, t94);
				let t104 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t102) {
					stjf_u8(t103, |j| (t104 as *mut u8).add(j));
				} else {
					stj_u8(t102, t103, |j| (t104 as *mut u8).add(j) as *mut u8);
				}
			}
			let t105: R<1> = R([vandq_u32(t93[0], live[0])]);
			x14 = x14.wrapping_add(x7);
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
}

/// `rl_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie84852a50376faf2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i096e30986a79374c(l, lid0, live, x0, x1, 5u32);
	if ((t0) != (1u32)) {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) == (0u32)) {
		t1 = 0u32;
	} else {
		let t2: u32;
		if ((x2) == (1u32)) {
			t2 = 1u32;
		} else {
			t2 = 4294967295u32;
		}
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `plan_lines_list_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8546e0fa30e9f16(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_wave`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie87b9e27d1fb4d24(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = i8b008846a4031683(l, lid0, live, t0, x1);
	let t2 = splat(20u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8835a0165756e3e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 80]; 16] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = i24e21c856eda1733(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i524ceb8a82eb5d04(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 32]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[16 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0); }
		let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t7 = bits(&t5);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t9 = bits(&t5);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t11 = bits(&t5);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12: R<1>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			t12 = i096028717b329210(l, lid0, t5, x2);
		}
		let t18 = bits(&t5);
		if t18 != 0 {
		    let j = 31 - t18.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t12)[j]);
		}
		let t19: R<1>;
		let t20 = bits(&t5);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i2caa2bd41f18fd1a(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
				t22[j] = t24;
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			let t25 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			t19 = i43b1945caa0dc020(l, lid0, t5, x0, t25);
		}
		let t26 = bits(&t5);
		if t26 != 0 {
		    let j = 31 - t26.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t19)[j]);
		}
		let t27: R<1>;
		let t28 = bits(&t5);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
		} else {
			t27 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t33 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t34: R<1> = R([vaddq_u32(t33[0], t27[0])]);
		let t35 = bits(&t5);
		if t35 != 0 {
		    let j = 31 - t35.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t34)[j]);
		}
		let t36 = x2 + splat64(344u64);
		let t37: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t38 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
		let t39 = bits(&t5);
		if t39 != 0 {
		    let j = 31 - t39.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t38)[j]);
		}
		let t40 = x2 + splat64(348u64);
		let t41: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t43 = bits(&t5);
		if t43 != 0 {
		    let j = 31 - t43.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t42)[j]);
		}
		let t44 = x2 + splat64(344u64);
		let t45: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t46 = t44 + splat64(48u64);
		let t47: [usize; 16] = core::array::from_fn(|j| t45[j].wrapping_add(48u64 as u64 as usize));
		let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
		let t49 = bits(&t5);
		if t49 != 0 { let j = 31 - t49.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t48[16 + j] as u64) << 32 | t48[j] as u64) as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32); }
		let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t5);
		for j in 0..16 { if t50[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0); }
		let t51 = x2 + splat64(336u64);
		let t52: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
		let t54 = x2 + t53;
		let t55 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
		let t56 = bits(&live);
		if t56 != 0 { let j = 31 - t56.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t55[16 + j] as u64) << 32 | t55[j] as u64) as u64 as usize as *const u8); }
		let t57 = x2 + splat64(344u64);
		let t58: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
		let t62 = bits(&live);
		if t62 != 0 { let j = 31 - t62.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t61[16 + j] as u64) << 32 | t61[j] as u64) as u64 as usize as *const u8); }
		let t63 = x2 + splat64(352u64);
		let t64: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
		let t68 = bits(&live);
		if t68 != 0 { let j = 31 - t68.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t67[16 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8); }
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let mut t71 = [0u32; 16];
			let mut t72 = t70;
			while t72 != 0 {
				let j = t72.trailing_zeros() as usize;
				t72 &= t72 - 1;
				let t73 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
				t71[j] = t73;
			}
			t69 = core::mem::transmute::<[u32; 16], R<1>>(t71);
		} else {
			let t74 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
			t69 = splat(t74);
		}
		let t75 = bits(&live);
		if t75 != 0 {
		    let j = 31 - t75.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t69)[j]);
		}
		let t76 = x2 + splat64(444u64);
		let t77: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t78 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
		let t79 = bits(&live);
		if t79 != 0 {
		    let j = 31 - t79.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t78)[j]);
		}
		let mut t80 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
		if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
			let t81 = x2 + splat64(392u64);
			let t82: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
			t80 = ne64(t83, splat64(0u64));
		}
		let mut t84 = Z2;
		let t85: R<1> = R([vandq_u32(live[0], t80[0])]);
		let t86: R<1> = R([vbicq_u32(live[0], t80[0])]);
		{
			let t87 = x2 + splat64(392u64);
			let t88: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
			let t90 = x2 + t89;
			t84 = R(core::array::from_fn(|r| vbslq_u32(t85[0], t90[r], t84[r])));
		}
		{
			let t91 = splat64(0u64);
			t84 = R(core::array::from_fn(|r| vbslq_u32(t86[0], t91[r], t84[r])));
		}
		let t92 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
		let t93 = bits(&live);
		if t93 != 0 { let j = 31 - t93.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t92[16 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8); }
		let t94: R<1>;
		let t95 = bits(&live);
		if t95.count_ones() <= 2 {
			let t96 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t97 = [0u32; 16];
			let mut t98 = t95;
			while t98 != 0 {
				let j = t98.trailing_zeros() as usize;
				t98 &= t98 - 1;
				let t99 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t96[16 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8);
				t97[j] = t99;
			}
			t94 = core::mem::transmute::<[u32; 16], R<1>>(t97);
		} else {
			t94 = i2c932108ba5b6433(l, lid0, live, x2);
		}
		let t100 = bits(&live);
		if t100 != 0 {
		    let j = 31 - t100.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t94)[j]);
		}
		let t101: u32;
		if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
			t101 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
		} else {
			t101 = 4294967295u32;
		}
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t101); }
		let t102 = x2 + splat64(432u64);
		let t103: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t104 = ldj_u32(|j| (t103[j] as *const u8) as *const u8);
		let t105 = bits(&live);
		if t105 != 0 {
		    let j = 31 - t105.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t104)[j]);
		}
		let t106 = x2 + splat64(436u64);
		let t107: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t108 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
		let t109 = bits(&live);
		if t109 != 0 {
		    let j = 31 - t109.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t108)[j]);
		}
		let t110 = x2 + splat64(432u64);
		let t111: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t112 = t110 + splat64(48u64);
		let t113: [usize; 16] = core::array::from_fn(|j| t111[j].wrapping_add(48u64 as u64 as usize));
		let t114 = core::mem::transmute::<R<2>, [u32; 32]>(t112);
		let t115 = bits(&live);
		if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t114[16 + j] as u64) << 32 | t114[j] as u64) as u64 as usize as *const u8); }
		let t116 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t116[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8b46ff15853b96b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(228usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = ia5efe7b374f5c47b(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `px_hash_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8b47a3bef3a520f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1: R<1> = R([vorrq_u32(x2[0], t0[0])]);
	let t2 = splat(2654435769u32);
	x4 = R([veorq_u32(t2[0], t1[0])]);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vcneq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<2>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t13 = [0u32; 32];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[16 + j] = (t16 >> 32) as u32;
				}
				t9 = core::mem::transmute::<[u32; 32], R<2>>(t13);
			} else {
				let t17 = splat(x5);
				t9 = ida10d64194e4ab8c(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<1>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
				let mut t22 = [0u32; 16];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t20[j], ((t21[16 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t18 = i6a7b18f3f38f0fb7(l, lid0, t8, x4, t9);
			}
			x4 = R([vbslq_u32(t8[0], t18[0], x4[0])]);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x4[0], t26[0])]);
	return res;
}

/// `cache_open_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8b9bdb68e9147d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `runs_set`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8cfb02f572f0a47(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

/// `st_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8d2e14df6c802c5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(16777216u32);
	let t6: R<1> = R([vandq_u32(t4[0], t5[0])]);
	let t7 = Z1;
	res = R([vcneq_u32(t6[0], t7[0])]);
	return res;
}

/// `consolidate_seal_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8e9c04db039ddb3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie90415540b8c228a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = Z1;
	x7 = t3;
	let t4 = splat(2u32);
	let t5: R<1> = R([vceqq_u32(x5[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9 = ifc9cb08542c37fc5(l, lid0, t7, x0b, x0i, x2, &mut x6, &mut x7);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		let t10 = splat(4294967295u32);
		t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
	}
	x8 = t6;
	let t11 = splat(4294967295u32);
	let t12: R<1> = R([vcneq_u32(x8[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
	if any(&t13) {
		let t14 = i13ffad5c58831fc3(l, lid0, t13, x0b, x0i, x2, x8, x3, x4);
		res = R([vbslq_u32(t13[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], t13[0])]);
	}
	if any(&live) {
		let t15 = splat(1u32);
		let t16: R<1> = R([vceqq_u32(x5[0], t15[0])]);
		let t17: R<1> = R([vceqq_u32(x5[0], t4[0])]);
		let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = i4847c2f7fad2fc11(l, lid0, t19, x0b, x0i, x2, 0i32 != 0, x3, x4);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21 = splat(7u32);
			let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			if any(&t23) {
				let t24 = icdc24df152d0fbae(l, lid0, t23, x0b, x0i, x1, x2);
				let mut t25 = Z1;
				let t26: R<1> = R([vandq_u32(t23[0], t24[0])]);
				let t27: R<1> = R([vbicq_u32(t23[0], t24[0])]);
				{
					t25 = R([vbslq_u32(t26[0], t15[0], t25[0])]);
				}
				{
					t25 = R([vbslq_u32(t27[0], t3[0], t25[0])]);
				}
				x6 = R([vbslq_u32(t23[0], t25[0], x6[0])]);
			}
			let t28: R<1> = R([vbicq_u32(live[0], t22[0])]);
			if any(&t28) {
				let t29 = splat(4u32);
				let t30: R<1> = R([vceqq_u32(x5[0], t29[0])]);
				let t31: R<1> = R([vandq_u32(t28[0], t30[0])]);
				let mut t32: R<1> = t30;
				if any(&t31) {
					let t33 = ix_on(t31, t0);
					let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 112);
					let t35: R<1>;
					let t36 = bits(&t31);
					if t36.count_ones() <= 2 {
						let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
						let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t39 = [0u32; 16];
						let mut t40 = t36;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
							t39[j] = t41;
						}
						t35 = core::mem::transmute::<[u32; 16], R<1>>(t39);
					} else {
						t35 = i4e7f85ed6c92bde8(l, lid0, t31, t34, x2);
					}
					let t42: R<1> = R([vceqq_u32(t35[0], t29[0])]);
					t32 = R([vbslq_u32(t31[0], t42[0], t32[0])]);
				}
				let t43: R<1> = R([vandq_u32(t28[0], t32[0])]);
				if any(&t43) {
					let t44 = i13f76e4b50ad4219(l, lid0, t43, x0b, x0i, x2, 0u32);
					let t45: R<1> = R([vmvnq_u32(t44[0])]);
					let t46: R<1> = R([vandq_u32(t43[0], t45[0])]);
					let mut t47: R<1> = t45;
					if any(&t46) {
						let t48 = i13f76e4b50ad4219(l, lid0, t46, x0b, x0i, x2, 1u32);
						let t49: R<1> = R([vmvnq_u32(t48[0])]);
						t47 = R([vbslq_u32(t46[0], t49[0], t47[0])]);
					}
					let mut t50 = Z1;
					let t51: R<1> = R([vandq_u32(t43[0], t47[0])]);
					let t52: R<1> = R([vbicq_u32(t43[0], t47[0])]);
					{
						t50 = R([vbslq_u32(t51[0], t15[0], t50[0])]);
					}
					{
						t50 = R([vbslq_u32(t52[0], t3[0], t50[0])]);
					}
					x6 = R([vbslq_u32(t43[0], t50[0], x6[0])]);
				}
				let t53: R<1> = R([vbicq_u32(t28[0], t32[0])]);
				if any(&t53) {
					let t54 = splat(3u32);
					let t55: R<1> = R([vceqq_u32(x5[0], t54[0])]);
					let t56: R<1> = R([vceqq_u32(x5[0], t29[0])]);
					let t57: R<1> = R([vorrq_u32(t55[0], t56[0])]);
					let t58: R<1> = R([vandq_u32(t53[0], t57[0])]);
					if any(&t58) {
						let t59 = splat64(0u64);
						let t60 = i4847c2f7fad2fc11(l, lid0, t58, x0b, x0i, x2, 1i32 != 0, t59, t3);
						let t61: R<1> = R([vcgtq_u32(t60[0], t3[0])]);
						let t62 = ix_on(t58, t0);
						let t63 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t62, 112);
						let t64: R<1>;
						let t65 = bits(&t58);
						if t65.count_ones() <= 2 {
							let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t63);
							let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let mut t68 = [0u32; 16];
							let mut t69 = t65;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j]);
								t68[j] = if t70 { u32::MAX } else { 0 };
							}
							t64 = core::mem::transmute::<[u32; 16], R<1>>(t68);
						} else {
							t64 = i9b718872bf565273(l, lid0, t58, t63, x2);
						}
						let t71: R<1> = R([vshrq_n_u32::<31>(t61[0])]);
						let t72: R<1> = R([vshrq_n_u32::<31>(t64[0])]);
						let t73: R<1> = R([vcneq_u32(t71[0], t72[0])]);
						let mut t74 = Z1;
						let t75: R<1> = R([vandq_u32(t58[0], t73[0])]);
						let t76: R<1> = R([vbicq_u32(t58[0], t73[0])]);
						{
							t74 = R([vbslq_u32(t75[0], t15[0], t74[0])]);
						}
						{
							t74 = R([vbslq_u32(t76[0], t3[0], t74[0])]);
						}
						x6 = R([vbslq_u32(t58[0], t74[0], x6[0])]);
					}
					let t77: R<1> = R([vbicq_u32(t53[0], t57[0])]);
					if any(&t77) {
						let t78 = ix_on(t77, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 112);
						let t80: R<1>;
						let t81 = bits(&t77);
						if t81.count_ones() <= 2 {
							let t82 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
							let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let mut t84 = [0u32; 16];
							let mut t85 = t81;
							while t85 != 0 {
								let j = t85.trailing_zeros() as usize;
								t85 &= t85 - 1;
								let t86 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t82[16 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
								t84[j] = t86;
							}
							t80 = core::mem::transmute::<[u32; 16], R<1>>(t84);
						} else {
							t80 = i1501218a68f73c85(l, lid0, t77, t79, x2);
						}
						let t87: R<1>;
						let t88 = bits(&t77);
						if t88.count_ones() <= 2 {
							let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let mut t90 = [0u32; 16];
							let mut t91 = t88;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], 0u32);
								t90[j] = t92;
							}
							t87 = core::mem::transmute::<[u32; 16], R<1>>(t90);
						} else {
							t87 = i76407ef7fb0397e1(l, lid0, t77, x2, t3);
						}
						let t93 = i44081c6275ae8056(l, lid0, t77, x0b, x0i, t87);
						let t94: R<1>;
						let t95 = bits(&t77);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let mut t97 = [0u32; 16];
							let mut t98 = t95;
							while t98 != 0 {
								let j = t98.trailing_zeros() as usize;
								t98 &= t98 - 1;
								let t99 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t96[j], 1u32);
								t97[j] = t99;
							}
							t94 = core::mem::transmute::<[u32; 16], R<1>>(t97);
						} else {
							t94 = i76407ef7fb0397e1(l, lid0, t77, x2, t15);
						}
						let t100 = i44081c6275ae8056(l, lid0, t77, x0b, x0i, t94);
						let t101: R<1>;
						let t102 = bits(&t77);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<1>, [u32; 16]>(t80);
							let t104 = core::mem::transmute::<R<2>, [u32; 32]>(t93);
							let t105 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
							let mut t106 = [0u32; 16];
							let mut t107 = t102;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t103[j], ((t104[16 + j] as u64) << 32 | t104[j] as u64) as i64, ((t105[16 + j] as u64) << 32 | t105[j] as u64) as i64);
								t106[j] = if t108 { u32::MAX } else { 0 };
							}
							t101 = core::mem::transmute::<[u32; 16], R<1>>(t106);
						} else {
							t101 = i567d57b89b0971a2(l, lid0, t77, t80, t93, t100);
						}
						let mut t109 = Z1;
						let t110: R<1> = R([vandq_u32(t77[0], t101[0])]);
						let t111: R<1> = R([vbicq_u32(t77[0], t101[0])]);
						{
							t109 = R([vbslq_u32(t110[0], t15[0], t109[0])]);
						}
						{
							t109 = R([vbslq_u32(t111[0], t3[0], t109[0])]);
						}
						x6 = R([vbslq_u32(t77[0], t109[0], x6[0])]);
					}
				}
			}
			let t112: R<1> = R([vceqq_u32(x6[0], t15[0])]);
			let t113 = ne64(x3, splat64(0u64));
			let t114: R<1> = R([vandq_u32(t112[0], t113[0])]);
			let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t116, 112);
				let t118 = ix_on(t115, t0);
				let t119 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t118, 112);
				let t120 = bits(&t115);
				if t120.count_ones() <= 2 {
					let t121 = core::mem::transmute::<R<2>, [u32; 32]>(t117);
					let t122 = core::mem::transmute::<R<1>, [u32; 16]>(t119);
					let t123 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
					let t124 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t125 = t120;
					while t125 != 0 {
						let j = t125.trailing_zeros() as usize;
						t125 &= t125 - 1;
						i98747490a51aa722(l, lid0, splat(u32::MAX), ((t121[16 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], ((t123[16 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], 1i32, 4294967295u32, 0u32);
					}
				} else {
					let t126 = splat(1i32 as u32);
					i530c0a62a65041a1(l, lid0, t115, t117, t119, x3, x4, t126, t11, t3);
				}
			}
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rows_init`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie91df85af503c493(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut R<1>, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t0].0[0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t8].0[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	ie9bd61efa50485c8(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `po_cheaper`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie92512bdf004e97e(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u64, x2: u32, x3: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `tot_a`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie943971df8d11813(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(128u32));
	return res;
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94bf0d23aeb4259(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `ch_fn_pattern`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94ee8b8d91ebc2c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x11, mut x13] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x6 = R([vsubq_u32(x2[0], t4[0])]);
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie6d81359eb43a327(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as i64, t9[j]);
				t10[j] = t12;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t5 = ie5cfa7e284c63913(l, lid0, live, x0, x1, x6);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		let t13: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			res = R([vbslq_u32(t14[0], t0[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15: R<1>;
			let t16 = bits(&live);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i2ff0bb08fdfb6826(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
					t19[j] = if t21 { u32::MAX } else { 0 };
				}
				t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				t15 = if8216ae3a36ffdfc(l, lid0, live, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
			}
			x7 = t15;
			let t22: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x8 = R([vsubq_u32(t22[0], t4[0])]);
			x9 = t1;
			x10 = 0u32;
			let mut t23 = live;
			loop {
				let t24 = splat(x10);
				let t25: R<1> = R([vcltq_u32(t24[0], x6[0])]);
				t23 = R([vandq_u32(t23[0], t25[0])]);
				if !any(&t23) { break; }
				let t26: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x10 & 31) as i32)))]);
				let t27: R<1> = R([vandq_u32(t26[0], t4[0])]);
				let t28: R<1> = R([vcneq_u32(t27[0], t1[0])]);
				let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
				{
					let t30: R<1>;
					let t31 = bits(&t29);
					if t31.count_ones() <= 2 {
						let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t33 = [0u32; 16];
						let mut t34 = t31;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), x10, t32[j] != 0);
							t33[j] = t35;
						}
						t30 = core::mem::transmute::<[u32; 16], R<1>>(t33);
					} else {
						let t36 = splat(x10);
						t30 = i64bf722434a89e9e(l, lid0, t29, t36, x7);
					}
					let t37: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t30[0], vdupq_n_u32(31))))]);
					let t38: R<1> = R([vorrq_u32(x9[0], t37[0])]);
					x9 = R([vbslq_u32(t29[0], t38[0], x9[0])]);
				}
				let t39: R<1> = R([vandq_u32(t23[0], live[0])]);
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41: R<1> = R([vandq_u32(x4[0], x8[0])]);
			let t42: R<1> = R([vcneq_u32(t41[0], t1[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				res = R([vbslq_u32(t43[0], t0[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t44: R<1> = R([vandq_u32(x9[0], x8[0])]);
				let t45: R<1> = R([vceqq_u32(t44[0], x8[0])]);
				let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
				{
					res = R([vbslq_u32(t46[0], t1[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
				if any(&live) {
					let t47: R<1> = R([vmvnq_u32(x9[0])]);
					x11 = R([vandq_u32(x8[0], t47[0])]);
					let t48: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31)))))]);
					let t49: R<1> = R([vandq_u32(t48[0], t4[0])]);
					let t50: R<1> = R([vceqq_u32(t49[0], t1[0])]);
					let t51: R<1> = R([vsubq_u32(x11[0], t4[0])]);
					let t52: R<1> = R([vandq_u32(x11[0], t51[0])]);
					let t53: R<1> = R([vcneq_u32(t52[0], t1[0])]);
					let t54: R<1> = R([vorrq_u32(t50[0], t53[0])]);
					let t55: R<1> = R([vandq_u32(live[0], t54[0])]);
					{
						res = R([vbslq_u32(t55[0], t0[0], res[0])]);
						live = R([vbicq_u32(live[0], t55[0])]);
					}
					if any(&live) {
						x12 = 1u32;
						let mut t56 = live;
						loop {
							let t57 = splat(if x12 < 3u32 { u32::MAX } else { 0 });
							t56 = R([vandq_u32(t56[0], t57[0])]);
							if !any(&t56) { break; }
							let t58: R<1>;
							let t59 = bits(&t56);
							if t59.count_ones() <= 2 {
								let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
								let t61 = core::mem::transmute::<R<1>, [u32; 16]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
								let mut t62 = [0u32; 16];
								let mut t63 = t59;
								while t63 != 0 {
									let j = t63.trailing_zeros() as usize;
									t63 &= t63 - 1;
									let t64 = i0497aa5f31fe3e14(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], 1u32.wrapping_add(x12));
									t62[j] = t64;
								}
								t58 = core::mem::transmute::<[u32; 16], R<1>>(t62);
							} else {
								let t65 = splat(1u32.wrapping_add(x12));
								t58 = ifd3afb788f5e3f41(l, lid0, t56, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], t65);
							}
							x13 = t58;
							let t66: R<1> = R([vcneq_u32(x13[0], t1[0])]);
							let t67 = splat(15u32);
							let t68: R<1> = R([vandq_u32(x13[0], t67[0])]);
							let t69: R<1> = R([vandq_u32(x9[0], x8[0])]);
							let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
							let t71: R<1> = R([vandq_u32(t66[0], t70[0])]);
							let t72: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
							let t73: R<1> = R([vandq_u32(t72[0], t67[0])]);
							let t74: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t73[0], vdupq_n_u32(31))))]);
							let t75: R<1> = R([vceqq_u32(x11[0], t74[0])]);
							let t76: R<1> = R([vandq_u32(t71[0], t75[0])]);
							let t77: R<1> = R([vandq_u32(t56[0], t76[0])]);
							{
								let t78 = splat(x12);
								res = R([vbslq_u32(t77[0], t78[0], res[0])]);
								live = R([vbicq_u32(live[0], t77[0])]);
							}
							let t79: R<1> = R([vandq_u32(t56[0], live[0])]);
							let t80 = x12;
							x12 = x12.wrapping_add(1u32);
							t56 = R([vandq_u32(t56[0], live[0])]);
						}
						if any(&live) {
							res = R([vbslq_u32(live[0], t0[0], res[0])]);
							live = R([vbicq_u32(live[0], live[0])]);
						}
					}
				}
			}
		}
	}
	res
}

/// `scan_marked`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie95a475b318d255a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, mut x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if ((x3) < ((x2).wrapping_add(2u32))) {
		res = 1i32 != 0;
		return res;
	}
	x3 = x3.wrapping_sub(x2.wrapping_add(2u32));
	let t0 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, x3.checked_div(2u32).unwrap_or(0));
	x4 = (x1.wrapping_add(((t0 as u32).wrapping_add(4u32.wrapping_mul(x3.checked_rem(2u32).unwrap_or(0))) as u64) as usize) as *const u32).read_unaligned();
	let t1: i32;
	if (((x3).checked_rem(2u32).unwrap_or(0)) == (1u32)) {
		t1 = (x4 == 4294967295u32) as i32;
	} else {
		let mut t2: bool = x4 == 4294967295u32;
		if !t2 {
			t2 = x4 == 4294967294u32;
		}
		t1 = t2 as i32;
	}
	res = t1 != 0;
	return res;
}

/// `enc_form`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie95de5869cc4d87b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z2;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = x1;
		return res;
	}
	let t3 = splat(1u32);
	let t4: R<1> = R([vceqq_u32(x0[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		res = sar64(x1, 18i64 as u32);
		return res;
	}
	let t6 = splat(2u32);
	let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], live[0])]);
	if any(&t8) {
		res = x1 & splat64(x3 as u64);
		return res;
	}
	let t9 = splat(3u32);
	let t10: R<1> = R([vceqq_u32(x0[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t10[0], live[0])]);
	if any(&t11) {
		res = x1 - x2;
		return res;
	}
	let t12 = splat(4u32);
	let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(t13[0], live[0])]);
	if any(&t14) {
		let t15 = sar64(x1, 18i64 as u32);
		let t16 = sar64(x2, 18i64 as u32);
		res = t15 - t16;
		return res;
	}
	let t17 = x1 & splat64(x3 as u64);
	let t18 = x2 & splat64(x3 as u64);
	res = t17 - t18;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie977d0e0e38663c2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ifb2f109cd06e1957(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9aa264a917e5573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7: R<2> = R([t6[0], t6[0]]);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t12[16 + j] as u64) << 32 | t12[j] as u64, (t13[16 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			i7fb008987893e92e(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `wave_filter_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9b6c2ab75d69178(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iddaebe3e2d5d900a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iddaebe3e2d5d900a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `anti_rows_anti_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9b95ae67141ce67(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i143d9d0747e7ef84(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `span_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9bd61efa50485c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t1), Z1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat(0i32 as u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t8, Z1) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[1]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		for j in 0..16 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<1> = R([vld1q_u32(t13xl.as_ptr().add(0))]);
		let t15: R<1> = R([vld1q_u32(t13xh.as_ptr().add(0))]);
		let t16 = cat_w(t14, t15);
		let t17: R<1> = R([t16[0]]);
		t4 = R([vbslq_u32(t6[0], t17[0], t4[0])]);
	}
	let t18 = words1(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20: R<1> = R([vaddq_u32(x1[0], t19[0])]);
	let t21 = words1(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `enc_cost`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9c6e8adeb442da2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: bool) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i49a101448e8aa1ce(l, lid0, live, x0);
	let t1: u64;
	if x2 {
		let t2 = i49a101448e8aa1ce(l, lid0, live, x1);
		t1 = t2.wrapping_add(128u64);
	} else {
		t1 = 0u64;
	}
	res = t0.wrapping_add(128u64).wrapping_add(t1);
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9ed0d0cd7f4ebe6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z1;
	let t5 = splat(x1);
	let t6 = ia1a11fd4cae6e899(l, lid0, live, t3, t4, t5);
}

/// `phase_encwords`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9fbaa3683968a17(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: u32) {
	let mut x14 = [[0u8; 32]; 16];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15] = [Z1; 12];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x3 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 192);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t4, 192);
	let t6: R<1> = R([t5[0]]);
	let t7 = t3 + cat_w(t6, Z1);
	x4 = lda_u32(t7, live);
	let mut t8 = live;
	loop {
		let t9 = bits(&t8);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t11[j];
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t12[j];
				let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t13[j];
				loop {
					if !(x4_j.wrapping_sub(x3_j) > 1u32) { break; }
					x5_j = x3_j.wrapping_add(x4_j).checked_div(2u32).unwrap_or(0);
					if ((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(192))) as usize as u64)) as u64)).wrapping_add(80u64) as *const *const u8).read_unaligned().wrapping_add((((((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(192))) as usize as u64)) as u64)).wrapping_add(80u64)).wrapping_add(60u64) as *const u32).read_unaligned()).wrapping_add(64u32)).wrapping_add((x5_j).wrapping_mul(32u32))).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) <= ((x2).wrapping_add(j as u32))) {
						x3_j = x5_j;
					} else {
						x4_j = x5_j;
					}
				}
				let mut t14 = words1(x3);
				t14[j] = x3_j as u32;
				x3 = regs1(t14);
				let mut t15 = words1(x4);
				t15[j] = x4_j as u32;
				x4 = regs1(t15);
				let mut t16 = words1(x5);
				t16[j] = x5_j as u32;
				x5 = regs1(t16);
			}
			break;
		}
		let t17: R<1> = R([vsubq_u32(x4[0], x3[0])]);
		let t18 = splat(1u32);
		let t19: R<1> = R([vcgtq_u32(t17[0], t18[0])]);
		t8 = R([vandq_u32(t8[0], t19[0])]);
		if !any(&t8) { break; }
		let t20: R<1> = R([vaddq_u32(x3[0], x4[0])]);
		x5 = R([vshlq_u32(t20[0], vdupq_n_s32(-1))]);
		let t21 = ix_on(t8, t1);
		let t22 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t21, 192);
		let t23 = ix_on(t8, t1);
		let t24 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t23, 192);
		let t25 = splat(64u32);
		let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
		let t27 = splat(32u32);
		let t28: R<1> = R([vmulq_u32(x5[0], t27[0])]);
		let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
		let t30 = splat(8u32);
		let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([t31[0]]);
		let t33 = t22 + cat_w(t32, Z1);
		let t34 = lda_u32(t33, t8);
		let t35 = iota(x2);
		let t36: R<1> = R([vcleq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(t8[0], t36[0])]);
		{
			x3 = R([vbslq_u32(t37[0], x5[0], x3[0])]);
		}
		let t38: R<1> = R([vbicq_u32(t8[0], t36[0])]);
		{
			x4 = R([vbslq_u32(t38[0], x5[0], x4[0])]);
		}
	}
	let t39 = ix_on(live, t1);
	let t40 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t39, 192);
	let t41 = splat(64u32);
	let t42: R<1> = R([vaddq_u32(t40[0], t41[0])]);
	let t43 = splat(32u32);
	let t44: R<1> = R([vmulq_u32(x3[0], t43[0])]);
	x6 = R([vaddq_u32(t42[0], t44[0])]);
	let t45 = ix_on(live, t1);
	let t46 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t45, 192);
	let t47: R<1> = R([x6[0]]);
	let t48 = t46 + cat_w(t47, Z1);
	x7 = lda_u32(t48, live);
	let t49 = ix_on(live, t1);
	let t50 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t49, 192);
	let t51 = splat(12u32);
	let t52: R<1> = R([vaddq_u32(x6[0], t51[0])]);
	let t53: R<1> = R([t52[0]]);
	let t54 = t50 + cat_w(t53, Z1);
	x8 = lda_u32(t54, live);
	let t55 = ix_on(live, t1);
	let t56 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t55, 192);
	let t57 = splat(16u32);
	let t58: R<1> = R([vaddq_u32(x6[0], t57[0])]);
	let t59: R<1> = R([t58[0]]);
	let t60 = t56 + cat_w(t59, Z1);
	x9 = lda_u32(t60, live);
	let t61 = ix_on(live, t1);
	let t62 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t61, 192);
	let t63 = splat(20u32);
	let t64: R<1> = R([vaddq_u32(x6[0], t63[0])]);
	let t65: R<1> = R([t64[0]]);
	let t66 = t62 + cat_w(t65, Z1);
	x10 = lda_u32(t66, live);
	let t67 = ix_on(live, t1);
	let t68 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t67, 192);
	let t69 = splat(24u32);
	let t70: R<1> = R([vaddq_u32(x6[0], t69[0])]);
	let t71: R<1> = R([t70[0]]);
	let t72 = t68 + cat_w(t71, Z1);
	x11 = lda_u32(t72, live);
	let t73 = ix_on(live, t1);
	let t74 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t73, 192);
	let t75 = splat(28u32);
	let t76: R<1> = R([vaddq_u32(x6[0], t75[0])]);
	let t77: R<1> = R([t76[0]]);
	let t78 = t74 + cat_w(t77, Z1);
	x12 = lda_u32(t78, live);
	let t79 = ix_on(live, t1);
	let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
	let t81 = splat(8u32);
	let t82: R<1> = R([vaddq_u32(x6[0], t81[0])]);
	let t83: R<1> = R([t82[0]]);
	let t84 = t80 + cat_w(t83, Z1);
	let t85 = lda_u32(t84, live);
	let t86 = iota(x2);
	x13 = R([vsubq_u32(t86[0], t85[0])]);
	let t87 = splat(1u32);
	let t88: R<1> = R([vceqq_u32(x9[0], t87[0])]);
	let mut t89 = Z1;
	let t90: R<1> = R([vandq_u32(live[0], t88[0])]);
	let t91: R<1> = R([vbicq_u32(live[0], t88[0])]);
	{
		t89 = R([vbslq_u32(t90[0], t0[0], t89[0])]);
	}
	{
		t89 = R([vbslq_u32(t91[0], x10[0], t89[0])]);
	}
	let t92 = splat(2u32);
	let t93: R<1> = R([vceqq_u32(x9[0], t92[0])]);
	let mut t94 = Z1;
	let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
	let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
	{
		t94 = R([vbslq_u32(t95[0], t0[0], t94[0])]);
	}
	{
		t94 = R([vbslq_u32(t96[0], x11[0], t94[0])]);
	}
	let t97 = i38c7001976501ebb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t89, t94, x12);
	let t98 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t98[j] != 0 { core::ptr::copy(((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	let t99: R<1> = R([vceqq_u32(x9[0], t87[0])]);
	let t100: R<1> = R([vandq_u32(live[0], t99[0])]);
	if any(&t100) {
		let t101 = i2a78c601d071267b(l, lid0, t100, x0b.wrapping_add(80u64 as usize), x0i, x10, x11);
		let t102 = core::mem::transmute::<R<1>, [u32; 16]>(t100);
		for j in 0..16 { if t102[j] != 0 { core::ptr::copy(((t101.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	}
	let t103: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let mut t104 = Z1;
	let t105: R<1> = R([vandq_u32(live[0], t103[0])]);
	let t106: R<1> = R([vbicq_u32(live[0], t103[0])]);
	{
		let t107 = splat(48u32);
		t104 = R([vbslq_u32(t105[0], t107[0], t104[0])]);
	}
	{
		let t108 = splat(56u32);
		t104 = R([vbslq_u32(t106[0], t108[0], t104[0])]);
	}
	let t109: R<1> = R([vaddq_u32(x7[0], t104[0])]);
	let t110 = splat64(x1 as usize as u64);
	x15 = i9b1c3f4b861184ea(l, lid0, live, t110, t109, 8u32);
	let t111: R<1> = R([vceqq_u32(x9[0], t92[0])]);
	let mut t112 = Z1;
	let t113: R<1> = R([vandq_u32(live[0], t111[0])]);
	let t114: R<1> = R([vbicq_u32(live[0], t111[0])]);
	{
		t112 = R([vbslq_u32(t113[0], x11[0], t112[0])]);
	}
	{
		t112 = R([vbslq_u32(t114[0], t0[0], t112[0])]);
	}
	let t115 = i8de4c1a7d614f228(l, lid0, live, x0b, x0i, x1, x7, x14.as_mut_ptr() as *const u8, 0u32, x8, t112, x13);
	let t116: R<1> = R([vmulq_u32(t81[0], x13[0])]);
	let t117: R<1> = R([vaddq_u32(x15[0], t116[0])]);
	let t118 = words1(t117);
	stj_u64(live, t115, |j| (x1 as *mut u8).add(t118[j] as usize * 1));
}

/// `consolidate_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9fbfef1d5ec71b0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i25387e31e9d877d6(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i69f60da5feb217b2(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i8b95d107efad8ea8(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t15) {
			ia571b793ab55fbfc(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i0695b21d57337786(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16);
		let t17 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `sk_clear`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `sk_vput`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1ff49f07fdfdc2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, mut x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<1> = R([t2[0]]);
		let t4: R<1> = R([vandq_u32(t3[0], vdupq_n_u32(255))]);
		let t5 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t6 = words1(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = shr64(x2, 7u64 as u32);
		x2 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t8[r], x2[r])));
	}
	let t9: R<1> = R([x2[0]]);
	let t10: R<1> = R([vandq_u32(t9[0], vdupq_n_u32(255))]);
	let t11 = splat(1u32);
	let t12: R<1> = R([vaddq_u32(x1[0], t11[0])]);
	let t13 = x1;
	x1 = t12;
	let t14 = words1(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea292f12d708543b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = ib6fb8de835a43ea0(l, lid0, live, x0, x1, x2);
	res = i4f183bad7316eb74(l, lid0, live, t0, x3 & 268435455u32, x4);
	return res;
}

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea5e9903751abb2e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = ie713fe6cb41d6eb5(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = ifcc406ae282bdf4e(l, lid0, live, t3, t2, t4);
		res = R([t5[0]]);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = i2af5ae17bf97d19d(l, lid0, live, t6, x2);
	let t8: R<1> = R([vmvnq_u32(t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i04388703f7e34912(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t11[0]), vreinterpretq_s32_u32(t17[0]))]);
		t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i3adde24757dddff6(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = i7ecf56055cb2881c(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vcneq_u32(x4[0], t25[0])]);
			t24 = R([vandq_u32(t24[0], t26[0])]);
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<1> = R([vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[0])]);
				t27 = R([vandq_u32(t27[0], t28[0])]);
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = if6376ba454eaeba6(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<2>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t34 = [0u32; 32];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[16 + j] = (t37 >> 32) as u32;
					}
					t31 = core::mem::transmute::<[u32; 32], R<2>>(t34);
				} else {
					let t38 = splat(x6);
					t31 = ida10d64194e4ab8c(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = R([vbslq_u32(t27[0], t39[0], x5[0])]);
				let t40: R<1> = R([vandq_u32(t27[0], live[0])]);
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42: R<1> = R([vandq_u32(t24[0], x5[0])]);
			{
				res = R([vbslq_u32(t42[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t43: R<1> = R([vandq_u32(t24[0], live[0])]);
			x4 = i7ecf56055cb2881c(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = R([vandq_u32(t24[0], live[0])]);
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `n_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea67eccbc5506dda(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `chains_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea71228e1b944816(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib1e659193659b360(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib1e659193659b360(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

