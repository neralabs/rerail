//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `atoms_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6cda26ab58397d6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	x4 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	let t0: R<1> = R([x2[0]]);
	let t1 = splat(x4);
	x5 = R([vandq_u32(t0[0], t1[0])]);
	loop {
		let t2 = splat(8u32);
		let t3: R<1> = R([vmulq_u32(t2[0], x5[0])]);
		let t4 = splat(x3);
		let t5: R<1> = R([vaddq_u32(t4[0], t3[0])]);
		let t6 = ix_on(live, t5);
		let t7 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t6, 1);
		let t8 = Z1;
		let t9: R<1> = R([vcneq_u32(t7[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
		if !any(&t10) { break; }
		let t11 = splat(1u32);
		let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t13 = splat(x4);
		x5 = R([vandq_u32(t12[0], t13[0])]);
	}
	let t14 = shr64(x2, 32u64 as u32);
	let t15: R<1> = R([t14[0]]);
	let t16 = splat(8u32);
	let t17: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t18 = splat(x3);
	let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
	let t20 = splat(4u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22 = words1(t21);
	stj_u32(live, t15, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t22[j] as usize * 1));
	let t23: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t24 = splat(x3);
	let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
	let t26 = splat(x1.wrapping_add(1u32));
	let t27 = words1(t25);
	stj_u32(live, t26, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
}

/// `po_line_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6d2a51a0716ea78(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5: R<1>) -> [[u8; 128]; 16] {
	let mut x6 = [[0u8; 128]; 16];
	let mut live = k;
	let mut res: [[u8; 128]; 16] = [[0u8; 128]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 128));
	let t3 = splat64(x2 as usize as u64);
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 128));
	let t5 = splat64(x3 as usize as u64);
	let t6 = words1(t1);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t6[j] as usize * 128));
	let t7 = ix_on(live, x5);
	let t8 = ld_u32(x1 as *const u8, t7, 1);
	let t9 = sx64(t8);
	let t10 = words1(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t10[j] as usize * 128));
	let t11 = splat(4u32);
	let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
	let t13 = ix_on(live, t12);
	let t14 = ld_u32(x1 as *const u8, t13, 1);
	let t15 = sx64(t14);
	let t16 = words1(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t16[j] as usize * 128));
	let t17 = splat(20u32);
	let t18: R<1> = R([vaddq_u32(x5[0], t17[0])]);
	let t19 = ix_on(live, t18);
	let t20 = ld_u32(x1 as *const u8, t19, 1);
	let t21 = splat(2u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26 = splat(1u32);
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	{
		let t27 = Z1;
		t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
	}
	let t28 = words1(t1);
	stj_u32(live, t23, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 128));
	let t29 = splat(1704u32);
	let t30: R<1> = R([vmulq_u32(t29[0], x4[0])]);
	let t31 = splat(336u32);
	let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
	let t33 = words1(t1);
	stj_u32(live, t32, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t33[j] as usize * 128));
	let t34 = words1(t1);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = splat(36u32);
	let t36: R<1> = R([vaddq_u32(x5[0], t35[0])]);
	let t37 = ix_on(live, t36);
	let t38 = ld_u32(x1 as *const u8, t37, 1);
	let t39 = splat(40u32);
	let t40: R<1> = R([vaddq_u32(x5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u32(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vshlq_n_u32::<7>(t1[0])]);
	let t44: R<1> = R([vshrq_n_u32::<25>(t1[0])]);
	let t45 = cat_w(t43, t44);
	let t46 = splat64((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as usize as u64) + t45;
	let t47 = cat_w(lo(t46), hi(t46));
	let t48 = ie707859d225c0d0b(l, lid0, live, x0, x1, t38, t42, t47);
	let mut t49 = Z1;
	let t50: R<1> = R([vandq_u32(live[0], t48[0])]);
	let t51: R<1> = R([vbicq_u32(live[0], t48[0])]);
	{
		let t52 = splat(1u32);
		t49 = R([vbslq_u32(t50[0], t52[0], t49[0])]);
	}
	{
		let t53 = Z1;
		t49 = R([vbslq_u32(t51[0], t53[0], t49[0])]);
	}
	let t54 = words1(t1);
	stj_u32(live, t49, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t54[j] as usize * 128));
	let t55 = ix_on(live, t1);
	let t56 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t55, 128);
	let t57 = Z1;
	let t58: R<1> = R([vcneq_u32(t56[0], t57[0])]);
	let mut t59 = Z1;
	let t60: R<1> = R([vandq_u32(live[0], t58[0])]);
	let t61: R<1> = R([vbicq_u32(live[0], t58[0])]);
	if any(&t60) {
		let t62 = ix_on(t60, t1);
		let t63 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize).wrapping_add(48u64 as usize) as *const u8, t62, 128);
		t59 = R([vbslq_u32(t60[0], t63[0], t59[0])]);
	}
	{
		t59 = R([vbslq_u32(t61[0], t57[0], t59[0])]);
	}
	let t64 = words1(t1);
	stj_u32(live, t59, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t64[j] as usize * 128));
	let t65 = ix_on(live, t1);
	let t66 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t65, 128);
	let t67: R<1> = R([vcneq_u32(t66[0], t57[0])]);
	let mut t68 = Z2;
	let t69: R<1> = R([vandq_u32(live[0], t67[0])]);
	let t70: R<1> = R([vbicq_u32(live[0], t67[0])]);
	if any(&t69) {
		let t71: R<2>;
		let t72 = bits(&t69);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 32];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75: *const u8 = ((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128));
				let t76 = i4342e5dcb58e215a(l, lid0, x1, t75);
				let t77: u64 = t76 as u64;
				t73[j] = t77 as u32;
				t73[16 + j] = (t77 >> 32) as u32;
			}
			t71 = core::mem::transmute::<[u32; 32], R<2>>(t73);
		} else {
			t71 = i608ff841299cf1a4(l, lid0, t69, x1, (x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32);
		}
		t68 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t71[r], t68[r])));
	}
	{
		let t78 = splat64(0i64 as u64);
		t68 = R(core::array::from_fn(|r| vbslq_u32(t70[0], t78[r], t68[r])));
	}
	let t79 = words1(t1);
	stj_u64(live, t68, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t79[j] as usize * 128));
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `ch_pv_term`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6ea7eb00ce0817f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut R<2>) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
	let t1 = splat(4294967294u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = iota(x2i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t5, 56);
		let t7: R<2>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i7e17651cd0fc679f(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = i0ede01b3b1094abd(l, lid0, t3, x1, t6, x4);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t3[0], t7[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t16 = splat(1u32);
		res = R([vbslq_u32(t3[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x6 = i5bb52577fc4c8f63(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t17 = splat(4294967295u32);
		let t18: R<1> = R([vcneq_u32(x6[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t25 = [0u32; 16];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 12u32);
					t25[j] = t27;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
			} else {
				t21 = ie9dee7158312ecf0(l, lid0, t19, x1, x6, 12u32);
			}
			let t28: R<1> = R([vcltq_u32(x4[0], t21[0])]);
			t20 = R([vbslq_u32(t19[0], t28[0], t20[0])]);
		}
		let t29: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t29) {
			let t30: R<2>;
			let t31 = bits(&t29);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t35 = [0u32; 32];
				let mut t36 = t31;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], t34[j]);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[16 + j] = (t38 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 32], R<2>>(t35);
			} else {
				t30 = if30d68ace53489cf(l, lid0, t29, x1, x6, x4);
			}
			(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t29[0], t30[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
			let t39 = splat(1u32);
			res = R([vbslq_u32(t29[0], t39[0], res[0])]);
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vcneq_u32(x6[0], t17[0])]);
			let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
			if any(&t41) {
				let t42 = iota(x2i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u64(x2b as *const u8, t43, 56);
				let t45 = ix_on(t41, t42);
				let t46 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t45, 56);
				let t47: R<2>;
				let t48 = bits(&t41);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t51 = [0u32; 32];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t47 = i8349fdfae9a40bd4(l, lid0, t41, x1, x6);
				}
				let t55 = splat64(((-1i32) as i64) as u64);
				let t56 = splat64(((-1i32) as i64) as u64);
				x7 = i9df262916e8be9a4(l, lid0, t41, x0, t44, t46, t47, t55, t56);
				let t57: R<1> = R([vceqq_u32(x7[0], t17[0])]);
				let mut t58 = Z1;
				let t59: R<1> = R([vandq_u32(t41[0], t57[0])]);
				let t60: R<1> = R([vbicq_u32(t41[0], t57[0])]);
				{
					let t61 = Z1;
					t58 = R([vbslq_u32(t59[0], t61[0], t58[0])]);
				}
				if any(&t60) {
					let t62 = ix_on(t60, t42);
					let t63 = ld_u64(x2b as *const u8, t62, 56);
					let t64 = cat_w(lo(x7), Z1);
					let t65 = ib50a72759a1b2530(l, lid0, t60, x0, t63, t64, &mut (*x5));
					t58 = R([vbslq_u32(t60[0], t65[0], t58[0])]);
				}
				res = R([vbslq_u32(t41[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			if any(&live) {
				let t66 = iota(x2i);
				let t67 = ix_on(live, t66);
				let t68 = ld_u64(x2b as *const u8, t67, 56);
				let t69 = ix_on(live, t66);
				let t70 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t69, 56);
				let t71 = i64bc1c7bca73450e(l, lid0, live, x0, x1, t68, t70, x3, x4, &mut (*x5));
				res = R([vbslq_u32(live[0], t71[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6fcc8334666a24c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	i7fbe4308d7227cd6(l, lid0, live, x0, x1, x2);
}

/// `st_side`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7097213ed0d2a53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `sk_group_emit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if73bd9d42e478513(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z1; 10];
	let mut x11 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[0])]);
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<1>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 16];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14: R<1> = R(core::array::from_fn(|r| vldw_u8((t13 as *const u8).add(16 * r))));
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(t15[0], x7[0])]);
			let t17: R<1> = R([vaddq_u32(t16[0], t10[0])]);
			let t18 = words1(t17);
			stjf_u8(t14, |j| (x1 as *mut u8).add(t18[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t19 = live;
		loop {
			let t20 = iota(x8);
			let t21 = splat(256u32);
			let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
			t19 = R([vandq_u32(t19[0], t22[0])]);
			if !any(&t19) { break; }
			let t23 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t24: R<1>;
			if all(&t19) {
				t24 = R(core::array::from_fn(|r| vldw_u8((t23 as *const u8).add(16 * r))));
			} else {
				let t25 = ix_on(t19, t20);
				t24 = ld_u8(x0.wrapping_add(80usize) as *const u8, t25, 1);
			}
			let t26 = splat(x2);
			let t27: R<1> = R([vaddq_u32(t26[0], x7[0])]);
			let t28: R<1> = R([vaddq_u32(t27[0], t20[0])]);
			let t29 = words1(t28);
			stj_u8(t19, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t19[0], live[0])]);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t31 = splat(256u32);
	x7 = R([vaddq_u32(x7[0], t31[0])]);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t32 = iota(x10);
		let t33: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t34 = Z2;
		let t35: R<1> = R([vmvnq_u32(t33[0])]);
		if any(&t33) {
			let mut t36: R<1>;
			if all(&t33) {
				let t37 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t36 = R([vld1q_u32(t37.add(0))]);
			} else {
				let t38 = ix_on(t33, t32);
				let t39 = x0.wrapping_add(336usize) as *const u32;
				let mut t40 = Z1;
				let t41 = words1(t38);
				t40 = ldj_u32(|j| t39.add(t41[j] as usize) as *const u8);
				t36 = t40;
			}
			let t42 = sx64(t36);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
				let mut t46 = [0u32; 32];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i421b93e78ad0d1d4(l, lid0, ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[16 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t46);
			} else {
				t43 = i6754608daadf64a0(l, lid0, t33, t42);
			}
			t34 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t43[r], t34[r])));
		}
		{
			let t50 = splat64(0u64);
			t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t50[r], t34[r])));
		}
		x11 = t34;
		let t51: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54: R<1>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t57 = [0u32; 16];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t56[16 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = t59;
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			} else {
				t54 = i90dca857219f549d(l, lid0, t51, x11);
			}
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t2[0], t52[0])]);
		}
		let t60 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t52, x3, x4, arg8);
		let t61 = iota(0u32);
		x12_0 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 8);
		x12_4 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 8);
		let t62: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let t63: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t62[0])]);
		{
			let t64 = splat(x2);
			let t65: R<1> = R([vaddq_u32(t64[0], x7[0])]);
			let t66: R<1> = R([vaddq_u32(t65[0], x12_0[0])]);
			let t67: R<1>;
			let t68 = bits(&t63);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(t66);
				let t70 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t71 = [0u32; 16];
				let mut t72 = t68;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = ic5de1b2bef998174(l, lid0, x1, t69[j], (t70[16 + j] as u64) << 32 | t70[j] as u64);
					t71[j] = t73;
				}
				t67 = core::mem::transmute::<[u32; 16], R<1>>(t71);
			} else {
				t67 = iea1ff49f07fdfdc2(l, lid0, t63, x1, t66, x11);
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = ib74f182592f6f703(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t74: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t75 = i421b93e78ad0d1d4(l, lid0, t74);
			let t76 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t75);
			let t77: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t78 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t77);
			x14 = x14.wrapping_add(t76.wrapping_add(t78));
			let t79 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t80: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t81: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t80[0])]);
		{
			let t82 = splat(x2);
			let t83: R<1> = R([vaddq_u32(t82[0], x7[0])]);
			let t84: R<1>;
			let t85 = bits(&t81);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
			let mut t87 = [0u32; 16];
			let mut t88 = t85;
			while t88 != 0 {
				let j = t88.trailing_zeros() as usize;
				t88 &= t88 - 1;
				let t89 = ic5de1b2bef998174(l, lid0, x1, t86[j], x13 as u64);
				t87[j] = t89;
			}
			t84 = core::mem::transmute::<[u32; 16], R<1>>(t87);
			x16 = t84;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t90: R<2>;
				let t91 = bits(&t81);
				let mut t92 = [0u32; 32];
				let mut t93 = t91;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t95 = i421b93e78ad0d1d4(l, lid0, t94);
					let t96: u64 = t95;
					t92[j] = t96 as u32;
					t92[16 + j] = (t96 >> 32) as u32;
				}
				t90 = core::mem::transmute::<[u32; 32], R<2>>(t92);
				let t97: R<1>;
				let t98 = bits(&t81);
				let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t90);
				let mut t101 = [0u32; 16];
				let mut t102 = t98;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ic5de1b2bef998174(l, lid0, x1, t99[j], (t100[16 + j] as u64) << 32 | t100[j] as u64);
					t101[j] = t103;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t101);
				let t104: R<1>;
				let t105 = bits(&t81);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t97);
				let mut t107 = [0u32; 16];
				let mut t108 = t105;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t110 = ic5de1b2bef998174(l, lid0, x1, t106[j], t109);
					t107[j] = t110;
				}
				t104 = core::mem::transmute::<[u32; 16], R<1>>(t107);
				x16 = t104;
				let t111 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t112 = splat(x14);
		res = R([vaddq_u32(x7[0], t112[0])]);
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t113 = iota(x20);
			let t114 = splat(x18);
			let t115: R<1> = R([vcltq_u32(t113[0], t114[0])]);
			if !all(&t115) { break; }
			let t116 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t117 = ne64(t116, splat64((-1i64) as u64));
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t119 = lt64s(splat64(0i64 as u64), t118);
			let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
			let mut t121 = Z1;
			let t122: R<1> = R([vmvnq_u32(t120[0])]);
			{
				let t123 = splat(1u32);
				t121 = R([vbslq_u32(t120[0], t123[0], t121[0])]);
			}
			{
				t121 = R([vbslq_u32(t122[0], t2[0], t121[0])]);
			}
			x19 = R([vaddq_u32(x19[0], t121[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let mut t124 = live;
		loop {
			let t125 = bits(&t124);
			if t125.count_ones() <= 2 {
				let mut t126 = t125;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut x19_j: u32 = t127[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t128: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t128 {
							t128 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t129: u32;
						if t128 {
							t129 = 1u32;
						} else {
							t129 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t129);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t130 = words1(x19);
					t130[j] = x19_j as u32;
					x19 = regs1(t130);
				}
				break;
			}
			let t131 = iota(x20);
			let t132 = splat(x18);
			let t133: R<1> = R([vcltq_u32(t131[0], t132[0])]);
			t124 = R([vandq_u32(t124[0], t133[0])]);
			if !any(&t124) { break; }
			let t134 = ix_on(t124, t131);
			let t135 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t134, 16);
			let t136 = ne64(t135, splat64((-1i64) as u64));
			let t137 = ix_on(t124, t131);
			let t138 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t137, 16);
			let t139 = lt64s(splat64(0i64 as u64), t138);
			let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t124[0], t140[0])]);
			let t143: R<1> = R([vbicq_u32(t124[0], t140[0])]);
			{
				let t144 = splat(1u32);
				t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
			}
			{
				t141 = R([vbslq_u32(t143[0], t2[0], t141[0])]);
			}
			let t145: R<1> = R([vaddq_u32(x19[0], t141[0])]);
			x19 = R([vbslq_u32(t124[0], t145[0], x19[0])]);
			let t146: R<1> = R([vandq_u32(t124[0], live[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let t147 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t147);
		let t148: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t149: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t148[0])]);
		{
			let t150 = splat(x2);
			let t151: R<1> = R([vaddq_u32(t150[0], x7[0])]);
			let t152: R<1>;
			let t153 = bits(&t149);
			let t154 = core::mem::transmute::<R<1>, [u32; 16]>(t151);
			let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
			let mut t156 = [0u32; 16];
			let mut t157 = t153;
			while t157 != 0 {
				let j = t157.trailing_zeros() as usize;
				t157 &= t157 - 1;
				let t158 = ic5de1b2bef998174(l, lid0, x1, t154[j], (t155[j] as usize).wrapping_mul(1) as u64);
				t156[j] = t158;
			}
			t152 = core::mem::transmute::<[u32; 16], R<1>>(t156);
		}
		let t159 = cat_w(lo(x19), Z1);
		let t160 = i90dca857219f549d(l, lid0, splat(u32::MAX), t159);
		x7 = R([vaddq_u32(x7[0], t160[0])]);
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t161 = iota(x22);
			let t162 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t163 = ne64(t162, splat64((-1i64) as u64));
			let t164 = splat(x18);
			let t165: R<1> = R([vcltq_u32(t161[0], t164[0])]);
			let t166: R<1> = R([vandq_u32(t165[0], t163[0])]);
			let t167 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t168 = lt64s(splat64(0i64 as u64), t167);
			x23 = R([vandq_u32(t166[0], t168[0])]);
			let mut t169 = Z1;
			let t170: R<1> = R([vmvnq_u32(x23[0])]);
			if any(&x23) {
				let t171 = ix_on(x23, t161);
				let t172 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t171, 16);
				let t173: R<1>;
				let t174 = bits(&x23);
				if t174.count_ones() <= 2 {
					let t175 = core::mem::transmute::<R<2>, [u32; 32]>(t172);
					let mut t176 = [0u32; 16];
					let mut t177 = t174;
					while t177 != 0 {
						let j = t177.trailing_zeros() as usize;
						t177 &= t177 - 1;
						let t178 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t175[16 + j] as u64) << 32 | t175[j] as u64);
						t176[j] = t178;
					}
					t173 = core::mem::transmute::<[u32; 16], R<1>>(t176);
				} else {
					t173 = i90dca857219f549d(l, lid0, x23, t172);
				}
				let t179 = ix_on(x23, t161);
				let t180 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t179, 16);
				let t181: R<1>;
				let t182 = bits(&x23);
				if t182.count_ones() <= 2 {
					let t183 = core::mem::transmute::<R<2>, [u32; 32]>(t180);
					let mut t184 = [0u32; 16];
					let mut t185 = t182;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t183[16 + j] as u64) << 32 | t183[j] as u64);
						t184[j] = t186;
					}
					t181 = core::mem::transmute::<[u32; 16], R<1>>(t184);
				} else {
					t181 = i90dca857219f549d(l, lid0, x23, t180);
				}
				let t187: R<1> = R([vaddq_u32(t173[0], t181[0])]);
				t169 = R([vbslq_u32(x23[0], t187[0], t169[0])]);
			}
			{
				t169 = R([vbslq_u32(t170[0], t2[0], t169[0])]);
			}
			let t188 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t169, x3, x4, arg8);
			let t189 = iota(0u32);
			x24_0 = ld_u32((t188.as_ptr() as *const u8) as *const u8, t189, 8);
			x24_4 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(4) as *const u8, t189, 8);
			let t190: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[0])]);
			if any(&t190) {
				let t191 = splat(x2);
				let t192: R<1> = R([vaddq_u32(t191[0], x7[0])]);
				let t193: R<1> = R([vaddq_u32(t192[0], x24_0[0])]);
				let t194 = ix_on(t190, t161);
				let t195 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t194, 16);
				let t196: R<1>;
				let t197 = bits(&t190);
				if t197.count_ones() <= 2 {
					let t198 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
					let t199 = core::mem::transmute::<R<2>, [u32; 32]>(t195);
					let mut t200 = [0u32; 16];
					let mut t201 = t197;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = ic5de1b2bef998174(l, lid0, x1, t198[j], (t199[16 + j] as u64) << 32 | t199[j] as u64);
						t200[j] = t202;
					}
					t196 = core::mem::transmute::<[u32; 16], R<1>>(t200);
				} else {
					t196 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t193, t195);
				}
				let t203 = ix_on(t190, t161);
				let t204 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t203, 16);
				let t205: R<1>;
				let t206 = bits(&t190);
				if t206.count_ones() <= 2 {
					let t207 = core::mem::transmute::<R<1>, [u32; 16]>(t196);
					let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t204);
					let mut t209 = [0u32; 16];
					let mut t210 = t206;
					while t210 != 0 {
						let j = t210.trailing_zeros() as usize;
						t210 &= t210 - 1;
						let t211 = ic5de1b2bef998174(l, lid0, x1, t207[j], (t208[16 + j] as u64) << 32 | t208[j] as u64);
						t209[j] = t211;
					}
					t205 = core::mem::transmute::<[u32; 16], R<1>>(t209);
				} else {
					t205 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t196, t204);
				}
			}
			x7 = R([vaddq_u32(x7[0], x24_4[0])]);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t212: *const u8;
	if x25 {
		t212 = x0.wrapping_add(2384usize);
	} else {
		t212 = x0.wrapping_add(51536usize);
	}
	x26 = t212;
	let t213: u32;
	if x25 {
		t213 = 4096u32;
	} else {
		t213 = 8192u32;
	}
	x27 = t213;
	x28 = t2;
	x29 = x3;
	loop {
		let t214 = iota(x29);
		let t215 = splat(x27);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		if !all(&t216) { break; }
		let t217 = (x26 as *const u32).add(x29 as usize);
		let t218: R<1> = R([vld1q_u32(t217.add(0))]);
		let t219: R<1> = R([vcneq_u32(t218[0], t2[0])]);
		let mut t220 = Z1;
		let t221: R<1> = R([vmvnq_u32(t219[0])]);
		{
			let t222 = splat(1u32);
			t220 = R([vbslq_u32(t219[0], t222[0], t220[0])]);
		}
		{
			t220 = R([vbslq_u32(t221[0], t2[0], t220[0])]);
		}
		x28 = R([vaddq_u32(x28[0], t220[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let mut t223 = live;
	loop {
		let t224 = bits(&t223);
		if t224.count_ones() <= 2 {
			let mut t225 = t224;
			while t225 != 0 {
				let j = t225.trailing_zeros() as usize;
				t225 &= t225 - 1;
				let t226 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
				let mut x28_j: u32 = t226[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t227: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t227 = 1u32;
					} else {
						t227 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t227);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t228 = words1(x28);
				t228[j] = x28_j as u32;
				x28 = regs1(t228);
			}
			break;
		}
		let t229 = iota(x29);
		let t230 = splat(x27);
		let t231: R<1> = R([vcltq_u32(t229[0], t230[0])]);
		t223 = R([vandq_u32(t223[0], t231[0])]);
		if !any(&t223) { break; }
		let mut t232: R<1>;
		if all(&t223) {
			let t233 = (x26 as *const u32).add(x29 as usize);
			t232 = R([vld1q_u32(t233.add(0))]);
		} else {
			let t234 = ix_on(t223, t229);
			let t235 = x26 as *const u32;
			let mut t236 = Z1;
			let t237 = words1(t234);
			t236 = ldj_u32(|j| t235.add(t237[j] as usize) as *const u8);
			t232 = t236;
		}
		let t238: R<1> = R([vcneq_u32(t232[0], t2[0])]);
		let mut t239 = Z1;
		let t240: R<1> = R([vandq_u32(t223[0], t238[0])]);
		let t241: R<1> = R([vbicq_u32(t223[0], t238[0])]);
		{
			let t242 = splat(1u32);
			t239 = R([vbslq_u32(t240[0], t242[0], t239[0])]);
		}
		{
			t239 = R([vbslq_u32(t241[0], t2[0], t239[0])]);
		}
		let t243: R<1> = R([vaddq_u32(x28[0], t239[0])]);
		x28 = R([vbslq_u32(t223[0], t243[0], x28[0])]);
		let t244: R<1> = R([vandq_u32(t223[0], live[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let t245 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t245);
	let t246: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t247: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t246[0])]);
	{
		let t248 = splat(x2);
		let t249: R<1> = R([vaddq_u32(t248[0], x7[0])]);
		let t250: R<1>;
		let t251 = bits(&t247);
		let t252 = core::mem::transmute::<R<1>, [u32; 16]>(t249);
		let t253 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
		let mut t254 = [0u32; 16];
		let mut t255 = t251;
		while t255 != 0 {
			let j = t255.trailing_zeros() as usize;
			t255 &= t255 - 1;
			let t256 = ic5de1b2bef998174(l, lid0, x1, t252[j], (t253[j] as usize).wrapping_mul(1) as u64);
			t254[j] = t256;
		}
		t250 = core::mem::transmute::<[u32; 16], R<1>>(t254);
		x30 = t250;
		if x25 {
			let t257: R<2>;
			let t258 = bits(&t247);
			let mut t259 = [0u32; 32];
			let mut t260 = t258;
			while t260 != 0 {
				let j = t260.trailing_zeros() as usize;
				t260 &= t260 - 1;
				let t261 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t262: u64 = t261;
				t259[j] = t262 as u32;
				t259[16 + j] = (t262 >> 32) as u32;
			}
			t257 = core::mem::transmute::<[u32; 32], R<2>>(t259);
			let t263: R<1>;
			let t264 = bits(&t247);
			let t265 = core::mem::transmute::<R<1>, [u32; 16]>(x30);
			let t266 = core::mem::transmute::<R<2>, [u32; 32]>(t257);
			let mut t267 = [0u32; 16];
			let mut t268 = t264;
			while t268 != 0 {
				let j = t268.trailing_zeros() as usize;
				t268 &= t268 - 1;
				let t269 = ic5de1b2bef998174(l, lid0, x1, t265[j], (t266[16 + j] as u64) << 32 | t266[j] as u64);
				t267[j] = t269;
			}
			t263 = core::mem::transmute::<[u32; 16], R<1>>(t267);
		}
	}
	let t270 = cat_w(lo(x28), Z1);
	let t271 = i90dca857219f549d(l, lid0, splat(u32::MAX), t270);
	let t272: u32;
	if x25 {
		let t273 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t272 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t273);
	} else {
		t272 = 0u32;
	}
	let t274 = splat(t272);
	let t275: R<1> = R([vaddq_u32(t271[0], t274[0])]);
	x7 = R([vaddq_u32(x7[0], t275[0])]);
	res = ibabe63f1d019ea4c(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if74a8acdfa6bcb37(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = id61a2bf01e4b8082(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i35bdedd5006cfd63(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vorrq_u32(t8[0], t11[0])]);
	let t13: R<1> = R([x3_8[0]]);
	let t14 = x3_0 + cat_w(t13, Z1);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vorrq_u32(t12[0], t17[0])]);
	let t19 = splat(1u32);
	let t20: R<1> = R([vsubq_u32(x3_12[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = x3_0 + cat_w(t21, Z1);
	let t23 = lda_u8(t22, live);
	let t24: R<1> = R([vcneq_u32(t23[0], t16[0])]);
	let t25: R<1> = R([vorrq_u32(t18[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z1;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t19[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t19[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
		let t35 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t35[j] != 0 { ((((t34[16 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 16];
		let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		for j in 0..16 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 16];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i6e5766a3a7982b13(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
		} else {
			t46 = i177fc53c00029a23(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t46[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if75c70fdfb518d91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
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

/// `phase_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7768fbeb63abe7e(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z1; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t1 + cat_w(t5, Z1);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t7 + cat_w(t11, Z1);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 48);
		let t15 = iota(x10);
		let t16: R<1> = R([vcltq_u32(t15[0], t14[0])]);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t19[0], t16[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vmvnq_u32(t20[0])]);
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t24 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, t20);
			t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = R([vbslq_u32(t22[0], t32[0], t21[0])]);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vmvnq_u32(t34[0])]);
		{
			let t37 = splat(1u32);
			t35 = R([vbslq_u32(t34[0], t37[0], t35[0])]);
		}
		{
			let t38 = Z1;
			t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
		}
		let t39 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
		let mut t42 = Z1;
		let t43: R<1> = R([vmvnq_u32(t41[0])]);
		{
			let t44 = splat(1u32);
			t42 = R([vbslq_u32(t41[0], t44[0], t42[0])]);
		}
		{
			let t45 = Z1;
			t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
		}
		let t46 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		if any(&t47) {
			x14 = R([vaddq_u32(x7[0], x12_0[0])]);
			x15 = R([vaddq_u32(x8[0], x13_0[0])]);
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<1>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
				let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t53);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t55);
				let mut t61 = [0u32; 16];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t56 = i869658fcd4733343(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t65: R<1> = R([vaddq_u32(t56[0], t64[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = t49 + cat_w(t66, Z1);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
			let t75: R<1> = R([t74[0]]);
			let t76 = t69 + cat_w(t75, Z1);
			sta_u32(t76, t47, x16);
			let t77: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let mut t78 = Z1;
			let t79: R<1> = R([vandq_u32(t47[0], t77[0])]);
			let t80: R<1> = R([vbicq_u32(t47[0], t77[0])]);
			{
				let t81 = splat(1u32);
				t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([t88[0]]);
			let t90 = t84 + cat_w(t89, Z1);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
			let t97: R<1> = R([t96[0]]);
			let t98 = t92 + cat_w(t97, Z1);
			sta_u32(t98, t47, x15);
			let t99: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 48);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z1;
			let t105: R<1> = R([vcneq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vandq_u32(t99[0], t105[0])]);
			let t107: R<1> = R([vandq_u32(t47[0], t106[0])]);
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112: R<1> = R([vmulq_u32(t72[0], x15[0])]);
				let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
				let t114: R<1> = R([t113[0]]);
				let t115 = t109 + cat_w(t114, Z1);
				sta_u32(t115, t107, x16);
			}
			let t116: R<1> = R([vbicq_u32(t47[0], t106[0])]);
			if any(&t116) {
				let t117: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
				let t118: R<1> = R([vandq_u32(t116[0], t117[0])]);
				if any(&t118) {
					x17 = 0u32;
					let t119: R<1>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 16];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)));
							t121[j] = t123;
						}
						t119 = core::mem::transmute::<[u32; 16], R<1>>(t121);
					} else {
						t119 = i54ce8d1602b191d5(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126: R<1> = R([vcltq_u32(t125[0], x18[0])]);
						t124 = R([vandq_u32(t124[0], t126[0])]);
						if !any(&t124) { break; }
						let t127: R<1>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 16];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = core::mem::transmute::<[u32; 16], R<1>>(t129);
						} else {
							let t132 = i5d1e6755a9f85b05(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = iaae0f4af55811534(l, lid0, t124, x0b, x0i, x16, t133);
						i86775277cdb3258d(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135: R<1> = R([vandq_u32(t124[0], live[0])]);
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x8 = R([vaddq_u32(x8[0], x13_4[0])]);
		x9 = x9.wrapping_add(x5);
	}
}

/// `sha_block`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if797aa93273647d8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<1>; 64] = [Z1; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z1; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12: R<1> = R([veorq_u32(t9[0], t11[0])]);
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<1> = R([vshlq_u32(x6[t13][0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
		x14 = R([veorq_u32(t12[0], t14[0])]);
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19: R<1> = R([veorq_u32(t16[0], t18[0])]);
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<1> = R([vshlq_u32(x6[t20][0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
		x15 = R([veorq_u32(t19[0], t21[0])]);
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23: R<1> = R([vaddq_u32(x6[t22][0], x14[0])]);
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25: R<1> = R([vaddq_u32(t23[0], x6[t24][0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], x15[0])]);
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31: R<1> = R([veorq_u32(t29[0], t30[0])]);
		let t32 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = R([veorq_u32(t31[0], t32[0])]);
		let t33: R<1> = R([vandq_u32(x20[0], x21[0])]);
		let t34: R<1> = R([vmvnq_u32(x20[0])]);
		let t35: R<1> = R([vandq_u32(t34[0], x22[0])]);
		x26 = R([veorq_u32(t33[0], t35[0])]);
		let t36: R<1> = R([vaddq_u32(x23[0], x25[0])]);
		let t37: R<1> = R([vaddq_u32(t36[0], x26[0])]);
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39: R<1> = R([vaddq_u32(t37[0], t38[0])]);
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = R([vaddq_u32(t39[0], x6[t40][0])]);
		let t41 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43: R<1> = R([veorq_u32(t41[0], t42[0])]);
		let t44 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = R([veorq_u32(t43[0], t44[0])]);
		let t45: R<1> = R([vandq_u32(x16[0], x17[0])]);
		let t46: R<1> = R([vandq_u32(x16[0], x18[0])]);
		let t47: R<1> = R([veorq_u32(t45[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(x17[0], x18[0])]);
		x29 = R([veorq_u32(t47[0], t48[0])]);
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = R([vaddq_u32(x19[0], x27[0])]);
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49: R<1> = R([vaddq_u32(x27[0], x28[0])]);
		x16 = R([vaddq_u32(t49[0], x29[0])]);
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52: R<1> = R([vaddq_u32(t51[0], x16[0])]);
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t52[0]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54: R<1> = R([vaddq_u32(t53[0], x17[0])]);
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t54[0]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56: R<1> = R([vaddq_u32(t55[0], x18[0])]);
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t56[0]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58: R<1> = R([vaddq_u32(t57[0], x19[0])]);
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t58[0]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60: R<1> = R([vaddq_u32(t59[0], x20[0])]);
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t60[0]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62: R<1> = R([vaddq_u32(t61[0], x21[0])]);
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t62[0]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64: R<1> = R([vaddq_u32(t63[0], x22[0])]);
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t64[0]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66: R<1> = R([vaddq_u32(t65[0], x23[0])]);
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t66[0]));
}

/// `wave_head_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7c87d6f09d6e60c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia4360e3f4d00b0d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia4360e3f4d00b0d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `killed_above`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if804f3aef80d692f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = i8311b69d8a8d79a0(l, lid0, live, x0, x1, x3);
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
			let t7 = i290fa16bad31cb97(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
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

/// `bi_kept`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if813f80f60be7217(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i86a88a7025391838(l, lid0, live, t0, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i86a88a7025391838(l, lid0, t3, t5, t6, x2);
		t4 = R([vbslq_u32(t3[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `wv_scans`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83438c425ead4a2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let [mut x2, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	x2 = ld_u32(x0 as *const u8, t0, 1);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcneq_u32(x2[0], t1[0])]);
	let t3 = splat(2u32);
	let t4: R<1> = R([vcneq_u32(x2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t5[0])]);
	let mut t7: R<1> = t5;
	if any(&t6) {
		let t8: R<1>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i1501218a68f73c85(l, lid0, t6, t14, x1);
		}
		let t15 = splat(255u32);
		let t16: R<1> = R([vcneq_u32(t8[0], t15[0])]);
		t7 = R([vbslq_u32(t6[0], t16[0], t7[0])]);
	}
	let t17: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t18: R<1> = t7;
	if any(&t17) {
		let t19: R<1>;
		let t20 = bits(&t17);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x0, t21[j]);
				t22[j] = t24;
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = i4e7f85ed6c92bde8(l, lid0, t17, t25, x1);
		}
		let t26: R<1> = R([vceqq_u32(t19[0], t3[0])]);
		t18 = R([vbslq_u32(t17[0], t26[0], t18[0])]);
	}
	let t27: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t27[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], t27[0])]);
	}
	if any(&live) {
		x3 = 0u32;
		let t29: R<1>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t32 = [0u32; 16];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x0, t31[j]);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
		} else {
			let t35 = splat64(x0 as usize as u64);
			t29 = i6b371e870e33c626(l, lid0, live, t35, x1);
		}
		x4 = t29;
		let mut t36 = live;
		loop {
			let t37 = splat(x3);
			let t38: R<1> = R([vcltq_u32(t37[0], x4[0])]);
			t36 = R([vandq_u32(t36[0], t38[0])]);
			if !any(&t36) { break; }
			let t39: R<1>;
			let t40 = bits(&t36);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t41[j], x3);
					t42[j] = t44;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t42);
			} else {
				let t45 = splat(x3);
				t39 = i76407ef7fb0397e1(l, lid0, t36, x1, t45);
			}
			let t46 = ix_on(t36, t39);
			x5 = ld_u32(x0 as *const u8, t46, 1);
			let t47: R<1> = R([vceqq_u32(x5[0], t3[0])]);
			let t48 = splat(4u32);
			let t49: R<1> = R([vceqq_u32(x5[0], t48[0])]);
			let t50: R<1> = R([vorrq_u32(t47[0], t49[0])]);
			let t51 = splat(5u32);
			let t52: R<1> = R([vceqq_u32(x5[0], t51[0])]);
			let t53: R<1> = R([vorrq_u32(t50[0], t52[0])]);
			let t54: R<1> = R([vandq_u32(t36[0], t53[0])]);
			{
				let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t54[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], t54[0])]);
			}
			let t56: R<1> = R([vandq_u32(t36[0], live[0])]);
			let t57 = x3;
			x3 = x3.wrapping_add(1u32);
			t36 = R([vandq_u32(t36[0], live[0])]);
		}
		if any(&live) {
			let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t58[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `sk_label_slot`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83b8e17a12650f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i39a4a961c3a90a2e(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `enc_for_reads`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8aece492cbed11c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i99ba57168d0dc66d(l, lid0, live, x0, 32u32);
	x3 = i0ad452a6699a07a1(l, lid0, live, t0.as_ptr());
	let mut t1: bool = x3 >= 2u64;
	if t1 {
		t1 = (x1 as u64) <= x3;
	}
	if t1 {
		let t2 = if0995d2b912835fc(l, lid0, live, t0.as_ptr(), x1);
		x4_0 = (t2.as_ptr() as *const u32).read_unaligned();
		x4_4 = (t2.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
		x4_8 = (t2.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x4_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x4_20 = (t2.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x4_24 = (t2.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
		x4_28 = (t2.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x4_44 = (t2.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t2.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t2.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		x4_56 = (t2.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
		x4_60 = (t2.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		if ((x4_0) == (5u32)) {
			let mut t3 = [0u8; 64];
			(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16);
			(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20);
			(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
			return res;
		}
	}
	let t4 = i6a3b36628f030456(l, lid0, live, t0.as_ptr());
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `clif_rows_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8d8ed746820873a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x7 = lda_u32(t4, live);
	x8 = i4d811ae6bb673851(l, lid0, live, x0, x4, x6);
	let t5: R<2>;
	let t6 = bits(&live);
	let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
	let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
	let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
	let mut t11 = [0u32; 32];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = i6e2977ae89456c5b(l, lid0, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[16 + j] = vgetq_lane_u32::<0>(t13[1]);
	}
	t5 = core::mem::transmute::<[u32; 32], R<2>>(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `k0_is_shape`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8da65be88ec2276(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<1> {
	let mut x2 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let mut t0 = splat(if (x0.wrapping_add(224usize) as *const i64).read_unaligned() == 0i64 { u32::MAX } else { 0 });
	if !((((x0.wrapping_add(224usize) as *const i64).read_unaligned()) == (0i64))) {
		let t1 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), x0, x1);
		let t2 = splat(18u32);
		t0 = R([vcneq_u32(t1[0], t2[0])]);
	}
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t0[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t0[0])]);
	}
	if any(&live) {
		let t4: R<1>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), x0, x1, 2u32);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = icf57b15e9e57f911(l, lid0, live, x0, x1, 2u32);
		}
		x2 = t4;
		let t9 = splat(4294967295u32);
		let t10: R<1> = R([vcneq_u32(x2[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		let mut t12: R<1> = t10;
		if any(&t11) {
			let t13: R<2>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t16 = [0u32; 32];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = icd45087a90455ab4(l, lid0, x0, t15[j]);
					let t19: u64 = t18 as u64;
					t16[j] = t19 as u32;
					t16[16 + j] = (t19 >> 32) as u32;
				}
				t13 = core::mem::transmute::<[u32; 32], R<2>>(t16);
			} else {
				let t20 = splat64(x0 as usize as u64);
				t13 = i2e36442fbb214c05(l, lid0, t11, t20, x2);
			}
			let t21 = eq64(t13, splat64((x0.wrapping_add(224usize) as *const i64).read_unaligned() as u64));
			t12 = R([vbslq_u32(t11[0], t21[0], t12[0])]);
		}
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_field_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92f26b78b5905cb(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `po_added`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if970ca69a8884664(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = i656208bb0ca58c3e(l, lid0, live, a0, 65536u64);
	let t1 = ic48619a771d6bc6f(l, lid0, live, t0, a1);
	let t2 = ib808d7228f9513aa(l, lid0, live, x2, t1);
	let t3 = ic48619a771d6bc6f(l, lid0, live, x1, t2);
	let t4 = i656208bb0ca58c3e(l, lid0, live, a2, 65536u64);
	res = ic48619a771d6bc6f(l, lid0, live, t3, t4);
	return res;
}

/// `wave_head_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if97b19c99a907041(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if984483fd4c3f8d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fx_wants`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9baf0ef4d8a2ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `enc_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cd2c00bcb1c604(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = ia5b25321855c4f39(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

/// `made_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa4348aa083c0079(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = 384u32.wrapping_add(16u32.wrapping_mul(x2));
	x5 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x0.wrapping_add((x4.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0 = i6e79adbd32c800ab(l, lid0, live, x1, 328u32.wrapping_add(x5), 328u32.wrapping_add(x5).wrapping_add(x6));
	if any(&live) { core::ptr::copy(t0.as_ptr(), x3 as *mut u8, 24); }
	res = 1i32 != 0;
	return res;
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `px_hash_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa8853ba4c459586(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i4f183bad7316eb74(l, lid0, live, x0, x1, x5);
			x4 = i2051413a3e6cf3cc(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `i128_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifab0b3874f00805b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> [[u8; 16]; 16] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0: R<1> = R([x0[0]]);
	x2 = cat_w(t0, Z1) * x1;
	let t1 = cat_w(lo(x0), Z1);
	let t2 = i3944897c5860e7e7(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = cat_w(lo(x0), Z1);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	{
		let t8 = splat64(0u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t4[r])));
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 16];
	let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
	let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
	for j in 0..16 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifabaa51b158064ca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
	}
	res
}

/// `sk_sat_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb0ed58d024ed8fa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + x1;
	let t1 = lt64(t0, x0);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(18446744073709551615u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6 = x0 + x1;
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb402c2fa5ac9eb6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i0634ea037a392563(l, lid0, live, x0, x1, x2);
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

/// `merge_encsum_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb468cdfce03973a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i5990b05322540f53(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb4ece01d054d77f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7f51195f2d5f0254(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7f51195f2d5f0254(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_agg_rel`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb675e8bacc06e11(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (2147483648u32 | x0.wrapping_shl(8u32 as u32)) | 4u32.wrapping_mul(x1).wrapping_add(x2);
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbc44c644352c743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((4u32 & 31) as i32))]);
	let t4: R<1> = R([vorrq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t6: R<1> = R([vorrq_u32(t4[0], t5[0])]);
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<1> = R([vshlq_u32(t8[0], vdupq_n_s32((12u32 & 31) as i32))]);
	x6 = R([vorrq_u32(t6[0], t9[0])]);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))]);
		x6 = R([vorrq_u32(x6[0], t12[0])]);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0802e85d949ee57f(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = x2 + splat64((x9 as u64).wrapping_mul(4u64));
		let t15 = Z1;
		sta_u32(t14, live, t15);
		let t16 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t17 = i0802e85d949ee57f(l, lid0, live, x0, 24u64);
	let t18 = x2 + splat64(1u64.wrapping_mul(4u64));
	sta_u32(t18, live, t17);
	let t19 = x2 + splat64(3u64.wrapping_mul(4u64));
	let t20 = splat(16u32);
	sta_u32(t19, live, t20);
	let t21 = x2 + splat64(4u64.wrapping_mul(4u64));
	sta_u32(t21, live, x6);
	let t22 = i0802e85d949ee57f(l, lid0, live, x0, 44u64);
	let t23 = x2 + splat64(5u64.wrapping_mul(4u64));
	sta_u32(t23, live, t22);
	let t24 = x2 + splat64(6u64.wrapping_mul(4u64));
	let t25 = splat(1u32);
	sta_u32(t24, live, t25);
	let t26: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t27 = x2 + splat64(7u64.wrapping_mul(4u64));
	sta_u32(t27, live, t26);
	let t28: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], x4[0])]);
	let t30 = x2 + splat64(8u64.wrapping_mul(4u64));
	sta_u32(t30, live, t29);
	let t31: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t32: R<1> = R([vaddq_u32(t31[0], x4[0])]);
	let t33: R<1> = R([vaddq_u32(t32[0], x5[0])]);
	let t34 = x2 + splat64(9u64.wrapping_mul(4u64));
	sta_u32(t34, live, t33);
	let t35 = i0802e85d949ee57f(l, lid0, live, x0, 40u64);
	let t36 = x2 + splat64(10u64.wrapping_mul(4u64));
	sta_u32(t36, live, t35);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t37 = i0802e85d949ee57f(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t38 = x2 + splat64((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64));
		sta_u32(t38, live, t37);
		let t39 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t40 = x2 + splat64(19u64.wrapping_mul(4u64));
	let t41 = splat(255u32);
	sta_u32(t40, live, t41);
	let t42 = x2 + splat64(20u64.wrapping_mul(4u64));
	let t43 = splat(14641u32);
	sta_u32(t42, live, t43);
	let t44 = i0802e85d949ee57f(l, lid0, live, x0, 16u64);
	let t45 = x2 + splat64(23u64.wrapping_mul(4u64));
	sta_u32(t45, live, t44);
	let t46 = i0802e85d949ee57f(l, lid0, live, x0, 80u64);
	let t47 = x2 + splat64(24u64.wrapping_mul(4u64));
	sta_u32(t47, live, t46);
	let t48 = i0802e85d949ee57f(l, lid0, live, x0, 12u64);
	let t49: R<1> = R([vaddq_u32(t48[0], t25[0])]);
	let t50 = x2 + splat64(25u64.wrapping_mul(4u64));
	sta_u32(t50, live, t49);
	let t51: R<1> = R([x8[0]]);
	let t52 = lt64(cat_w(t51, Z1), x1);
	let mut t53 = Z1;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	{
		let t56 = splat(7u32);
		let t57: R<1> = R([vaddq_u32(x8[0], t56[0])]);
		let t58: R<1> = R([vshlq_u32(t57[0], vdupq_n_s32(-3))]);
		let t59 = splat(8u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		t53 = R([vbslq_u32(t54[0], t60[0], t53[0])]);
	}
	{
		let t61 = Z1;
		t53 = R([vbslq_u32(t55[0], t61[0], t53[0])]);
	}
	let t62 = x2 + splat64(30u64.wrapping_mul(4u64));
	sta_u32(t62, live, t53);
}

/// `enc_raw`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbc72c0c9cd1f534(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a6: u32 = (x0.wrapping_add(80usize).wrapping_add(56usize) as *const u32).read_unaligned();
    let a7: u32 = (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned();
    let a8: u32 = (x0.wrapping_add(80usize).wrapping_add(52usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = ia5b25321855c4f39(l, lid0, live, x0, a1.wrapping_add(x2), a2);
		return res;
	}
	if ((a0) == (1u32)) {
		let t0 = i5214bf92d9ec2f69(l, lid0, live, x0, a3, x2);
		let t1 = i45ced1c6e7bab206(l, lid0, live, a4, a3);
		res = ia5b25321855c4f39(l, lid0, live, x0, t0, t1);
		return res;
	}
	if ((a0) == (2u32)) {
		let t2 = i5214bf92d9ec2f69(l, lid0, live, x0, a3, x2);
		res = t2 as i64;
		return res;
	}
	if ((a0) == (3u32)) {
		res = (a5.wrapping_add((a6.wrapping_add(8u32.wrapping_mul(a3.wrapping_mul(a7).wrapping_add(x2))) as u64) as usize) as *const i64).read_unaligned();
		return res;
	}
	res = (a5.wrapping_add((a8.wrapping_add(4u32.wrapping_mul(a3.wrapping_mul(a7.wrapping_add(1u32)).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `st_key_ar`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbdf1c5eaa55e07d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = i6b371e870e33c626(l, lid0, live, t0, x1);
	let t2 = i4abf703d0837b218(l, lid0, live, x0, x1);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(1u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = Z1;
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = R([vsubq_u32(t1[0], t3[0])]);
	return res;
}

/// `tr_key_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc0f394f048a7536(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = x1;
	x5 = 0u32;
	't0: loop {
		if !(x5.wrapping_add(x2) < x3) { break; }
		't1: {
			if (((((x0).wrapping_shr(((8u32).wrapping_add(x5)) as u32)) & (1u32))) == (0u32)) {
				break 't1;
			}
			if ((x4) == (0u32)) {
				res = x5;
				return res;
			}
			let t2 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	if ((((x0) & (255u32))) != (0u32)) {
		if ((x4) == (0u32)) {
			res = (x0 & 255u32).wrapping_sub(1u32);
			return res;
		}
		let t4 = x4;
		x4 = x4.wrapping_sub(1u32);
	}
	res = x3.wrapping_sub(1u32);
	return res;
}

/// `probe_price`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc1c6fe76d630537(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i134db8613b1ab0de(l, lid0, t0, t3, x5);
		let t5: R<1> = R([x2[0]]);
		let t6 = splat(15u32);
		x7 = R([vandq_u32(t5[0], t6[0])]);
		let t7 = iota(0u32);
		let t8 = ix_on(t0, t7);
		let t9 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vtstq_u32(t9[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(t0[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(t0[0], t10[0])]);
		if any(&t12) {
			let t14 = Z1;
			let t15: R<1> = R([vcgtq_u32(x3[0], t14[0])]);
			let t16 = ix_on(t12, t7);
			let t17 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t16, 80);
			let t18 = splat(8u32);
			let t19: R<1> = R([vmulq_u32(t18[0], x7[0])]);
			let t20 = splat(648u32);
			let t21: R<1> = R([vaddq_u32(t20[0], t19[0])]);
			let t22: R<1> = R([t21[0]]);
			let t23 = t17 + cat_w(t22, Z1);
			let t24 = lda_u64(t23, t12);
			let t25 = ne64(t24, splat64(0u64));
			let t26: R<1> = R([vandq_u32(t15[0], t25[0])]);
			let t27: R<1> = R([vshrq_n_u32::<31>(t26[0])]);
			t11 = R([vbslq_u32(t12[0], t27[0], t11[0])]);
		}
		if any(&t13) {
			let t28: R<1>;
			let t29 = bits(&t13);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t35 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t34, (t30[16 + j] as u64) << 32 | t30[j] as u64, t31[j]);
					t32[j] = if t35 { u32::MAX } else { 0 };
				}
				t28 = core::mem::transmute::<[u32; 16], R<1>>(t32);
			} else {
				t28 = ife2e909c0022efcc(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t36: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
			t11 = R([vbslq_u32(t13[0], t36[0], t11[0])]);
		}
		x8 = R([vtstq_u32(t11[0], t11[0])]);
		let mut t37 = Z2;
		let t38: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t39: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t40 = splat64(1u64);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], t37[r])));
		}
		if any(&t39) {
			let t41 = ix_on(t39, t7);
			let t42 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t41, 80);
			let t43 = ix_on(t39, t7);
			let t44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t43, 80);
			let t45: R<1> = R([vsubq_u32(t42[0], t44[0])]);
			let t46 = cat_w(lo(t45), Z1);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t37[r])));
		}
		let t47 = x4 + t37;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t47[r], x4[r])));
		let t48 = ix_on(t0, t7);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t48, 80);
		let t49: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `sk_page_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc23fee657993e91(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([x2[0]]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = R([vbslq_u32(t7[0], t9[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `probe_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc5f4532ed387681(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) -> [u8; 208] {
	let mut x4 = [0u8; 208];
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	let t0 = i7c8a71a5198880cf(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 208); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(1u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(x2 as u64);
	let t1 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x4.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(((t1[16 + j] as u64) << 32 | t1[j] as u64) as i64); }
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc74e0efb45e3bd0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

