//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `xt_full`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a56240d19f65836(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 8] {
	let mut x12 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(120)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `ch_pv_term`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a71bae91933c630(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut R<2>) -> R<1> {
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
		let t6 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t5, 128);
		let t7: R<2>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i01864e48641fe75f(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = if172a82a83213251(l, lid0, t3, x1, t6, x4);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t3[0], t7[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t16 = splat(1u32);
		res = R([vbslq_u32(t3[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x6 = ic93c42f92a049708(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t17 = splat(4294967295u32);
		let t18: R<1> = R([vcneq_u32(x6[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 12u32);
					t25[j] = t27;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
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
				let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t35 = [0u32; 16];
				let mut t36 = t31;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], t34[j]);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t35);
			} else {
				t30 = ie2dd5800d7881037(l, lid0, t29, x1, x6, x4);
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
				let t44 = ld_u64(x2b as *const u8, t43, 128);
				let t45 = ix_on(t41, t42);
				let t46 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t45, 128);
				let t47: R<2>;
				let t48 = bits(&t41);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t51 = [0u32; 16];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t47 = i8349fdfae9a40bd4(l, lid0, t41, x1, x6);
				}
				let t55 = splat64(((-1i32) as i64) as u64);
				let t56 = splat64(((-1i32) as i64) as u64);
				x7 = i8879e90130c64060(l, lid0, t41, x0, t44, t46, t47, t55, t56);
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
					let t63 = ld_u64(x2b as *const u8, t62, 128);
					let t64 = cat_w(lo(x7), Z1);
					let t65 = i3fa33d6c9ecdfd8b(l, lid0, t60, x0, t63, t64, &mut (*x5));
					t58 = R([vbslq_u32(t60[0], t65[0], t58[0])]);
				}
				res = R([vbslq_u32(t41[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			if any(&live) {
				let t66 = iota(x2i);
				let t67 = ix_on(live, t66);
				let t68 = ld_u64(x2b as *const u8, t67, 128);
				let t69 = ix_on(live, t66);
				let t70 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t69, 128);
				let t71 = ifeac7376d74af133(l, lid0, live, x0, x1, t68, t70, x3, x4, &mut (*x5));
				res = R([vbslq_u32(live[0], t71[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ow_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a75f6cc06133c1a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = ia86ca38497f779f5(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = ia86ca38497f779f5(l, lid0, t0, x0b, x0i, x2, t7);
		let t9 = ne64(t5, t8);
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a98d90487dd19e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `wv_map_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a9ca8b6f1771897(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>, x7: R<1>, x8: R<1>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z1; 3];
	let mut x12 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i799ee5f73faa8141(l, lid0, live, x4, &mut (*x5), x6);
	let t1 = splat(x9);
	x10 = R([vandq_u32(t0[0], t1[0])]);
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let mut t4 = Z1;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x10[0])]);
		let t8: R<1> = R([t7[0]]);
		x12 = t5 + cat_w(t8, Z1);
		let t9 = addrs_w(x12, t2);
		let t10: R<1> = R([vandq_u32(x7[0], t2[0])]);
		if any(&t10) {
			let t11: R<1>;
			let t12 = bits(&t2);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
			} else {
				t11 = i37864869d0862691(l, lid0, t2, x12);
			}
			x13 = t11;
			let t17: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t18 = splat(7u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vceqq_u32(t19[0], x4[0])]);
			let t21: R<1> = R([vandq_u32(t2[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i0510321f63713252(l, lid0, t21, t23, t24, x2, x4, x13, &mut (*x5), x6);
				t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
			}
			let t26: R<1> = R([vandq_u32(t2[0], t22[0])]);
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i71baa845be572bd0(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					icd6747b5aa9dac9c(l, lid0, t26, x12, x8);
				}
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		} else {
			let t31 = Z1;
			x14 = ifa235788f3a6c942(l, lid0, t2, x12, t31, x8);
			let t32 = splat(4294967295u32);
			let t33: R<1> = R([vceqq_u32(x14[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t2[0], t33[0])]);
			if any(&t34) {
				t4 = R([vorrq_u32(t4[0], t34[0])]);
			}
			let t35: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
			if any(&t35) {
				let t36: R<1> = R([vceqq_u32(x14[0], t31[0])]);
				let t37: R<1> = R([vandq_u32(t35[0], t36[0])]);
				{
					live = R([vbicq_u32(live[0], t37[0])]);
				}
			}
		}
		let t38: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
		if any(&t38) {
			let t39 = splat(1u32);
			let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
			let t41 = splat(x9);
			let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
			x10 = R([vbslq_u32(t38[0], t42[0], x10[0])]);
		}
		let t43: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t44 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
}

/// `merge_enc_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ae07010479e9f9d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b2a03d73231b1bc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ib57779e0cfac104c(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 16], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `layer_serves`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b7af77037dc3ee4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x3 = x2 <= a0;
	x4 = 0u32;
	loop {
		let mut t0: bool = x4 < x2;
		if t0 {
			t0 = x3;
		}
		if !t0 { break; }
		x3 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1.wrapping_shr((4u32.wrapping_mul(x4) as u64) as u32) as u32) & 15u32);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	if x3 {
		res = 1i32 != 0;
		return res;
	}
	let mut t2: bool = x2 == 1u32;
	if t2 {
		t2 = a2 != (0u64 as u64 as usize as *const u8);
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = a3 != 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		let t5 = i82c196956b6d4d35(l, lid0, live, a2, (x1 as u32) & 15u32);
		t4 = t5 != (0u64 as u64 as usize as *const u8);
	}
	if t4 {
		res = 1i32 != 0;
		return res;
	}
	x5 = 0u32;
	x6 = id58af15ebada9a13(l, lid0, live, x0);
	't6: loop {
		if !(x5 < x6) { break; }
		x7 = i2c591d154bbbacce(l, lid0, live, x0, x5);
		x8 = (x7.wrapping_add(0usize) as *const u32).read_unaligned();
		x9 = (x7.wrapping_add(4usize) as *const u32).read_unaligned();
		let mut t7: bool = x9 == 2u32;
		if !t7 {
			t7 = x9 == 3u32;
		}
		let t8: i32;
		if t7 {
			t8 = (x8 >= x2) as i32;
		} else {
			let mut t9: bool = x9 == 0u32;
			if t9 {
				t9 = x8 == x2;
			}
			t8 = t9 as i32;
		}
		x10 = t8 != 0;
		x11 = 0u32;
		loop {
			let mut t10: bool = x11 < x2;
			if t10 {
				t10 = x10;
			}
			if !t10 { break; }
			let t11 = i812924939c0dbe85(l, lid0, live, x7, x11);
			x10 = t11 == ((x1.wrapping_shr((4u32.wrapping_mul(x11) as u64) as u32) as u32) & 15u32);
			let t12 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		if x10 {
			res = 1i32 != 0;
			return res;
		}
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b82f67f19904546(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_shl(8u64 as u32) | 128u64;
	x2 = 0u32;
	loop {
		if !((x1 & 9223372036854775808u64) == 0u64) { break; }
		x1 = x1.wrapping_shl(1u64 as u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `wv_down`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b84dd4e4cb489a6(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	res = R([vcneq_u32(x0[0], t0[0])]);
	return res;
}

/// `sk_share`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba7e7d4a9126123(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(40u32);
	let t1: R<1> = R([vcgtq_u32(x0[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(0u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6: R<1> = R([vsubq_u32(t0[0], x0[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = shlv64(splat64(1u64), t7);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t8[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `probe_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba972e6b1c11e16(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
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
		let t4 = i8606449c724b172b(l, lid0, t0, t3, x5);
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
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t32 = [0u32; 8];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t35 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t34, (t30[8 + j] as u64) << 32 | t30[j] as u64, t31[j]);
					t32[j] = if t35 { u32::MAX } else { 0 };
				}
				t28 = core::mem::transmute::<[u32; 8], R<1>>(t32);
			} else {
				t28 = iacd36fc02d8f000c(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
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

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bb8f25b24b4b020(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = ib57779e0cfac104c(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bd6995aea069824(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: u32 = 0;
	let mut x31: u64 = 0;
	let mut x38: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let [mut x22, mut x23, mut x32, mut x35, mut x36, mut x37, mut x39, mut x40, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x55, mut x56, mut x33_0, mut x41_0, mut x42_0, mut x33_4, mut x33_8, mut x33_12, mut x33_16, mut x33_20, mut x33_24, mut x33_25, mut x33_26, mut x33_28] = [Z1; 31];
	let mut x34 = Z2;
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
	let t15 = i9772a13c6a743c15(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t16);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x20 = i3c46e1469933f40d(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t18 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x19.wrapping_sub(1u32));
	let t19 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = i8b9f583bcaa74dcc(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vmvnq_u32(t22[0])]);
	{
		let t25 = splat(x19);
		t23 = R([vbslq_u32(t22[0], t25[0], t23[0])]);
	}
	{
		let t26 = Z1;
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	x22 = t23;
	let t27 = splat(2u32);
	let t28: R<1> = R([vaddq_u32(x22[0], t27[0])]);
	let t29 = splat(2u32.wrapping_mul(x20));
	x23 = R([vaddq_u32(t28[0], t29[0])]);
	x24 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x25 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x26 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t30 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x27 = t30.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x28 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x29 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x30 = 0u32;
	let mut t31 = live;
	loop {
		let t32 = splat(x30);
		let t33: R<1> = R([vcltq_u32(t32[0], x23[0])]);
		t31 = R([vandq_u32(t31[0], t33[0])]);
		if !any(&t31) { break; }
		x31 = i7cf1c823bd3f8253(l, lid0, t31, t15.as_ptr(), x17, x22, x23, x30, x29, x9, x10, arg8);
		x30 = x31.wrapping_shr(32u64 as u32) as u32;
		let t34 = iota(x9);
		let t35 = splat(x31 as u32);
		let t36: R<1> = R([vcltq_u32(t34[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vandq_u32(t31[0], t36[0])]);
		let t39: R<1> = R([vbicq_u32(t31[0], t36[0])]);
		if any(&t38) {
			let mut t40: R<1>;
			if all(&t38) {
				let t41 = (x29 as *const u32).add(x9 as usize);
				t40 = R([vld1q_u32(t41.add(0))]);
			} else {
				let t42 = ix_on(t38, t34);
				let t43 = x29 as *const u32;
				let mut t44 = Z1;
				let t45 = words1(t42);
				t44 = ldj_u32(|j| t43.add(t45[j] as usize) as *const u8);
				t40 = t44;
			}
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t39[0], t21[0], t37[0])]);
		}
		x32 = t37;
		x33_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_28 = t21;
		let t46: R<1> = R([vcneq_u32(x32[0], t21[0])]);
		let t47: R<1> = R([vandq_u32(t31[0], t46[0])]);
		if any(&t47) {
			let t48 = ic171945e7a3207a3(l, lid0, t47, t15.as_ptr(), x17, x18, x22, x32);
			let t49 = iota(0u32);
			let t50 = ix_on(t47, t49);
			let t51 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t50, 32);
			x33_0 = R([vbslq_u32(t47[0], t51[0], x33_0[0])]);
			let t52 = ix_on(t47, t49);
			let t53 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t52, 32);
			x33_4 = R([vbslq_u32(t47[0], t53[0], x33_4[0])]);
			let t54 = ix_on(t47, t49);
			let t55 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(8) as *const u8, t54, 32);
			x33_8 = R([vbslq_u32(t47[0], t55[0], x33_8[0])]);
			let t56 = ix_on(t47, t49);
			let t57 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(12) as *const u8, t56, 32);
			x33_12 = R([vbslq_u32(t47[0], t57[0], x33_12[0])]);
			let t58 = ix_on(t47, t49);
			let t59 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(16) as *const u8, t58, 32);
			x33_16 = R([vbslq_u32(t47[0], t59[0], x33_16[0])]);
			let t60 = ix_on(t47, t49);
			let t61 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(20) as *const u8, t60, 32);
			x33_20 = R([vbslq_u32(t47[0], t61[0], x33_20[0])]);
			let t62 = ix_on(t47, t49);
			let t63 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(24) as *const u8, t62, 32);
			let t64: R<1> = R([vtstq_u32(t63[0], t63[0])]);
			x33_24 = R([vbslq_u32(t47[0], t64[0], x33_24[0])]);
			let t65 = ix_on(t47, t49);
			let t66 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(25) as *const u8, t65, 32);
			let t67: R<1> = R([vtstq_u32(t66[0], t66[0])]);
			x33_25 = R([vbslq_u32(t47[0], t67[0], x33_25[0])]);
			let t68 = ix_on(t47, t49);
			let t69 = ld_u16((t48.as_ptr() as *const u8).wrapping_add(26) as *const u8, t68, 32);
			x33_26 = R([vbslq_u32(t47[0], t69[0], x33_26[0])]);
			let t70 = ix_on(t47, t49);
			let t71 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(28) as *const u8, t70, 32);
			x33_28 = R([vbslq_u32(t47[0], t71[0], x33_28[0])]);
		}
		let mut t72 = Z2;
		let t73: R<1> = R([vandq_u32(t31[0], x33_24[0])]);
		let t74: R<1> = R([vbicq_u32(t31[0], x33_24[0])]);
		if any(&t73) {
			let mut t75 = [[0u8; 32]; 8];
			let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t80[j]); (t75[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t82[j] != 0); (t75[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t83[j] != 0); (t75[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t84[j] as u16); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t85[j]); }
			let t86: R<2>;
			let t87 = bits(&t73);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 16];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t91 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t90);
					t88[j] = vgetq_lane_u32::<0>(t91[0]);
					t88[8 + j] = vgetq_lane_u32::<0>(t91[1]);
				}
				t86 = core::mem::transmute::<[u32; 16], R<2>>(t88);
			} else {
				t86 = i1b2a03d73231b1bc(l, lid0, t73, t75.as_ptr() as *const u8, 0u32);
			}
			t72 = R(core::array::from_fn(|r| vbslq_u32(t73[0], t86[r], t72[r])));
		}
		{
			let t92 = splat64(0u64);
			t72 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t92[r], t72[r])));
		}
		x34 = t72;
		let mut t93 = Z1;
		let t94: R<1> = R([vandq_u32(t31[0], x33_24[0])]);
		let t95: R<1> = R([vbicq_u32(t31[0], x33_24[0])]);
		if any(&t94) {
			let mut t96 = [[0u8; 32]; 8];
			let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t105 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t96[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t97[j]); (t96[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t98[j]); (t96[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t99[j]); (t96[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t100[j]); (t96[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t101[j]); (t96[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t102[j]); (t96[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t103[j] != 0); (t96[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t104[j] != 0); (t96[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t105[j] as u16); (t96[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t106[j]); }
			let t107: R<1>;
			let t108 = bits(&t94);
			if t108.count_ones() <= 2 {
				let t109 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
				let mut t110 = [0u32; 8];
				let mut t111 = t108;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112: *const u8 = ((t96.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t113 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t112, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t107 = ib1927813117edc68(l, lid0, t94, t17.as_ptr(), t96.as_ptr() as *const u8, 0u32, x34);
			}
			t93 = R([vbslq_u32(t94[0], t107[0], t93[0])]);
		}
		{
			t93 = R([vbslq_u32(t95[0], t21[0], t93[0])]);
		}
		x35 = t93;
		let t114: R<1> = R([vandq_u32(x33_24[0], x33_25[0])]);
		let t115: R<1> = R([vceqq_u32(x35[0], t21[0])]);
		x36 = R([vandq_u32(t114[0], t115[0])]);
		let mut t116 = Z1;
		let t117: R<1> = R([vandq_u32(t31[0], x36[0])]);
		let t118: R<1> = R([vbicq_u32(t31[0], x36[0])]);
		{
			t116 = R([vbslq_u32(t117[0], x32[0], t116[0])]);
		}
		{
			t116 = R([vbslq_u32(t118[0], t21[0], t116[0])]);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t119 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t120 = 2u32 as usize;
			stj_u32(t31, t116, |j| t119.add(j * t120) as *mut u8);
		} else {
			let t121: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t122 = words1(t121);
			stj_u32(t31, t116, |j| (arg8_x7 as *mut u32).add(t122[j] as usize) as *mut u8);
		}
		let t123: R<1> = R([x34[0]]);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t124 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t125 = 2u32 as usize;
			stj_u32(t31, t123, |j| t124.add(j * t125) as *mut u8);
		} else {
			let t126: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t127 = words1(t126);
			stj_u32(t31, t123, |j| (arg8_x7 as *mut u32).add(t127[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t31);
		x37 = t21;
		x38 = 0u32;
		let mut t128 = t31;
		loop {
			let t129 = splat(x38);
			let t130: R<1> = R([vcgtq_u32(t34[0], t129[0])]);
			let t131: R<1> = R([vandq_u32(x36[0], t130[0])]);
			let t132: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t133: R<1> = R([vandq_u32(t131[0], t132[0])]);
			t128 = R([vandq_u32(t128[0], t133[0])]);
			if !any(&t128) { break; }
			let mut t134 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x38)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t135: R<1> = R([x34[0]]);
				let t136 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x38).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t134 = R([vceqq_u32(t136[0], t135[0])]);
			}
			let t137: R<1> = R([vandq_u32(t128[0], t134[0])]);
			let mut t138: R<1> = t134;
			if any(&t137) {
				let t139: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t140 = splat(t139);
				let t141 = ic171945e7a3207a3(l, lid0, t137, t15.as_ptr(), x17, x18, x22, t140);
				let mut t142 = [[0u8; 32]; 8];
				let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t142[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t143[j]); (t142[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t144[j]); (t142[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t145[j]); (t142[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t146[j]); (t142[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t147[j]); (t142[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t148[j]); (t142[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t149[j] != 0); (t142[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t150[j] != 0); (t142[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t151[j] as u16); (t142[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t152[j]); }
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157: *const u8 = ((t141.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159 = ie231d162c4343063(l, lid0, splat(u32::MAX), t157, t158);
						t155[j] = vgetq_lane_u32::<0>(t159[0]);
					}
					t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
				} else {
					t153 = idfce1e775d109b6b(l, lid0, t137, t141.as_ptr() as *const u8, 0u32, t142.as_ptr() as *const u8, 0u32);
				}
				t138 = R([vbslq_u32(t137[0], t153[0], t138[0])]);
			}
			let t160: R<1> = R([vandq_u32(t128[0], t138[0])]);
			{
				let t161 = splat(x38);
				x37 = R([vbslq_u32(t160[0], t161[0], x37[0])]);
			}
			let t162: R<1> = R([vandq_u32(t128[0], live[0])]);
			let t163 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t164: R<1> = R([vceqq_u32(x37[0], t21[0])]);
		x39 = R([vandq_u32(x36[0], t164[0])]);
		let mut t165 = Z1;
		let t166: R<1> = R([vandq_u32(t31[0], x39[0])]);
		let t167: R<1> = R([vbicq_u32(t31[0], x39[0])]);
		if any(&t166) {
			let mut t168 = [[0u8; 32]; 8];
			let t169 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t168[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t169[j]); (t168[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t170[j]); (t168[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t171[j]); (t168[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t172[j]); (t168[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t173[j]); (t168[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t174[j]); (t168[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t175[j] != 0); (t168[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t176[j] != 0); (t168[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t177[j] as u16); (t168[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t178[j]); }
			let t179: R<1>;
			let t180 = bits(&t166);
			if t180.count_ones() <= 2 {
				let mut t181 = [0u32; 8];
				let mut t182 = t180;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = ((t168.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t184 = i1bf0e2360d1269d2(l, lid0, splat(u32::MAX), t183);
					t181[j] = vgetq_lane_u32::<0>(t184[0]);
				}
				t179 = core::mem::transmute::<[u32; 8], R<1>>(t181);
			} else {
				t179 = i9b26401d099d4eb7(l, lid0, t166, t168.as_ptr() as *const u8, 0u32);
			}
			t165 = R([vbslq_u32(t166[0], t179[0], t165[0])]);
		}
		{
			let t185 = Z1;
			t165 = R([vbslq_u32(t167[0], t185[0], t165[0])]);
		}
		x40 = t165;
		let mut t186 = Z1;
		let t187: R<1> = R([vandq_u32(t31[0], x39[0])]);
		let t188: R<1> = R([vbicq_u32(t31[0], x39[0])]);
		{
			let t189 = splat(1u32);
			t186 = R([vbslq_u32(t187[0], t189[0], t186[0])]);
		}
		{
			let t190 = Z1;
			t186 = R([vbslq_u32(t188[0], t190[0], t186[0])]);
		}
		let t191 = ib959f363e7329cc2(l, lid0, t31, t186, x9, x10, arg8);
		let t192 = iota(0u32);
		let t193 = ix_on(t31, t192);
		x41_0 = ld_u32((t191.as_ptr() as *const u8) as *const u8, t193, 8);
		let t194 = ib959f363e7329cc2(l, lid0, t31, x40, x9, x10, arg8);
		let t195 = ix_on(t31, t192);
		x42_0 = ld_u32((t194.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196: R<1>;
		let t197 = bits(&t31);
		if t197.count_ones() <= 2 {
			let mut t198 = [0u32; 8];
			let mut t199 = t197;
			while t199 != 0 {
				let j = t199.trailing_zeros() as usize;
				t199 &= t199 - 1;
				let t200 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t198[j] = t200;
			}
			t196 = core::mem::transmute::<[u32; 8], R<1>>(t198);
		} else {
			let t201 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 32u32);
			t196 = splat(t201);
		}
		x43 = t196;
		let t202: R<1>;
		let t203 = bits(&t31);
		if t203.count_ones() <= 2 {
			let mut t204 = [0u32; 8];
			let mut t205 = t203;
			while t205 != 0 {
				let j = t205.trailing_zeros() as usize;
				t205 &= t205 - 1;
				let t206 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t204[j] = t206;
			}
			t202 = core::mem::transmute::<[u32; 8], R<1>>(t204);
		} else {
			let t207 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 40u32);
			t202 = splat(t207);
		}
		x44 = t202;
		let t208: R<1>;
		let t209 = bits(&t31);
		if t209.count_ones() <= 2 {
			let mut t210 = [0u32; 8];
			let mut t211 = t209;
			while t211 != 0 {
				let j = t211.trailing_zeros() as usize;
				t211 &= t211 - 1;
				let t212 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t210[j] = t212;
			}
			t208 = core::mem::transmute::<[u32; 8], R<1>>(t210);
		} else {
			let t213 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 56u32);
			t208 = splat(t213);
		}
		x45 = t208;
		let t214: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
		let t215 = splat(x25);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		let t217: R<1> = R([vandq_u32(x39[0], t216[0])]);
		let t218: R<1> = R([vaddq_u32(x44[0], x42_0[0])]);
		let t219: R<1> = R([vaddq_u32(t218[0], x40[0])]);
		let t220 = splat(x26);
		let t221: R<1> = R([vcleq_u32(t219[0], t220[0])]);
		let t222: R<1> = R([vandq_u32(t217[0], t221[0])]);
		let t223: R<1> = R([vaddq_u32(x45[0], x41_0[0])]);
		let t224 = splat(x27);
		let t225: R<1> = R([vcltq_u32(t223[0], t224[0])]);
		x46 = R([vandq_u32(t222[0], t225[0])]);
		x47 = t21;
		let t226: R<1> = R([vandq_u32(t31[0], x46[0])]);
		if any(&t226) {
			let t227: R<1>;
			let t228 = bits(&t226);
			if t228.count_ones() <= 2 {
				let mut t229 = [0u32; 8];
				let mut t230 = t228;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t229[j] = t231;
				}
				t227 = core::mem::transmute::<[u32; 8], R<1>>(t229);
			} else {
				let t232 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 88u32, 1u32);
				t227 = splat(t232);
			}
			let t233: R<1> = R([vaddq_u32(t227[0], x44[0])]);
			x48 = R([vaddq_u32(t233[0], x42_0[0])]);
			x49 = x33_8;
			let mut t234 = t226;
			loop {
				let mut t235 = [[0u8; 32]; 8];
				let t236 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t235[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t236[j]); (t235[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t237[j]); (t235[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t238[j]); (t235[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t239[j]); (t235[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t240[j]); (t235[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t241[j]); (t235[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t242[j] != 0); (t235[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t243[j] != 0); (t235[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t244[j] as u16); (t235[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t245[j]); }
				let t246 = t235.as_ptr() as *const u8;
				let t247 = ib57779e0cfac104c(l, lid0, t234, t246, 0u32, &mut x49, &mut x50);
				x51 = R([vbslq_u32(t234[0], t247[0], x51[0])]);
				let t248 = Z1;
				let t249: R<1> = R([vcneq_u32(t247[0], t248[0])]);
				let t250: R<1> = R([vcneq_u32(x51[0], t21[0])]);
				let t251: R<1> = R([vandq_u32(t249[0], t250[0])]);
				t234 = R([vandq_u32(t234[0], t251[0])]);
				if !any(&t234) { break; }
				x52 = 0u32;
				let mut t252 = t234;
				loop {
					let t253 = splat(x52);
					let t254: R<1> = R([vcltq_u32(t253[0], x51[0])]);
					t252 = R([vandq_u32(t252[0], t254[0])]);
					if !any(&t252) { break; }
					let t255: R<1> = R([vshlq_u32(x50[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x52) & 31) as i32)))]);
					let t256: R<1> = R([vandq_u32(t255[0], vdupq_n_u32(255))]);
					let t257 = x48;
					x48 = R([vsubq_u32(x48[0], t252[0])]);
					let t258 = words1(t257);
					stj_u8(t252, t256, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t258[j] as usize * 1));
					let t259: R<1> = R([vandq_u32(t252[0], live[0])]);
					let t260 = x52;
					x52 = x52.wrapping_add(1u32);
				}
			}
			let t261: R<1> = R([vaddq_u32(x44[0], x42_0[0])]);
			let t262: R<1> = R([vaddq_u32(t261[0], x40[0])]);
			let t263: R<1>;
			let t264 = bits(&t226);
			if t264.count_ones() <= 2 {
				let mut t265 = [0u32; 8];
				let mut t266 = t264;
				while t266 != 0 {
					let j = t266.trailing_zeros() as usize;
					t266 &= t266 - 1;
					let t267 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t265[j] = t267;
				}
				t263 = core::mem::transmute::<[u32; 8], R<1>>(t265);
			} else {
				let t268 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 64u32, 8u32);
				t263 = splat(t268);
			}
			let t269: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
			let t270 = splat(8u32);
			let t271: R<1> = R([vmulq_u32(t270[0], t269[0])]);
			let t272: R<1> = R([vaddq_u32(t263[0], t271[0])]);
			let t273 = cat_w(lo(t262), Z1);
			let t274 = words1(t272);
			stj_u64(t226, t273, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t274[j] as usize * 1));
			let t275: R<1>;
			let t276 = bits(&t226);
			if t276.count_ones() <= 2 {
				let mut t277 = [0u32; 8];
				let mut t278 = t276;
				while t278 != 0 {
					let j = t278.trailing_zeros() as usize;
					t278 &= t278 - 1;
					let t279 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t277[j] = t279;
				}
				t275 = core::mem::transmute::<[u32; 8], R<1>>(t277);
			} else {
				let t280 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 72u32, 8u32);
				t275 = splat(t280);
			}
			let t281: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
			let t282: R<1> = R([vmulq_u32(t270[0], t281[0])]);
			let t283: R<1> = R([vaddq_u32(t275[0], t282[0])]);
			let t284 = words1(t283);
			stj_u64(t226, x34, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t284[j] as usize * 1));
			let t285 = splat(x24);
			let t286: R<1> = R([vaddq_u32(t285[0], x43[0])]);
			let t287: R<1> = R([vaddq_u32(t286[0], x41_0[0])]);
			x47 = R([vbslq_u32(t226[0], t287[0], x47[0])]);
		}
		let t288 = (x28 as *mut u32).add(x9 as usize);
		if all(&t31) {
			vst1q_u32(t288.add(0), x47[0]);
		} else {
			stj_u32(t31, x47, |j| t288.add(j) as *mut u8);
		}
		let mut t289 = Z1;
		let t290: R<1> = R([vandq_u32(t31[0], x46[0])]);
		let t291: R<1> = R([vbicq_u32(t31[0], x46[0])]);
		{
			let t292 = splat(1u32);
			t289 = R([vbslq_u32(t290[0], t292[0], t289[0])]);
		}
		{
			let t293 = Z1;
			t289 = R([vbslq_u32(t291[0], t293[0], t289[0])]);
		}
		x53 = i6223205258cc3a4b(l, lid0, t31, t289, x9, x10, arg8);
		let mut t294 = Z1;
		let t295: R<1> = R([vandq_u32(t31[0], x46[0])]);
		let t296: R<1> = R([vbicq_u32(t31[0], x46[0])]);
		{
			t294 = R([vbslq_u32(t295[0], x40[0], t294[0])]);
		}
		{
			let t297 = Z1;
			t294 = R([vbslq_u32(t296[0], t297[0], t294[0])]);
		}
		x54 = i6223205258cc3a4b(l, lid0, t31, t294, x9, x10, arg8);
		i1524a186ede64168(l, lid0, t31);
		let t298 = Z1;
		let t299: R<1> = R([vceqq_u32(t34[0], t298[0])]);
		let t300: R<1> = R([vandq_u32(t31[0], t299[0])]);
		{
			let t301 = bits(&t300);
			let t302 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
			let t303 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
			let t304 = core::mem::transmute::<R<1>, [u32; 8]>(x44);
			let mut t305 = t301;
			while t305 != 0 {
				let j = t305.trailing_zeros() as usize;
				t305 &= t305 - 1;
				ic1abf1badf47cabd(l, lid0, t17.as_ptr(), x24, t302[j], x53, t303[j], t304[j], x54);
			}
		}
		i1524a186ede64168(l, lid0, t31);
		let t306: R<1> = R([vcneq_u32(x33_28[0], t21[0])]);
		let t307: R<1> = R([vandq_u32(x33_24[0], t306[0])]);
		let t308: R<1> = R([vandq_u32(t31[0], t307[0])]);
		if any(&t308) {
			x55 = x35;
			let t309: R<1> = R([vmvnq_u32(x33_25[0])]);
			let t310: R<1> = R([vceqq_u32(x35[0], t21[0])]);
			let t311: R<1> = R([vandq_u32(t309[0], t310[0])]);
			let t312: R<1> = R([vandq_u32(t308[0], t311[0])]);
			if any(&t312) {
				let mut t313 = [[0u8; 32]; 8];
				let t314 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t315 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t319 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t322 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t323 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t313[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t314[j]); (t313[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t315[j]); (t313[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t316[j]); (t313[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t317[j]); (t313[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t318[j]); (t313[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t319[j]); (t313[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t320[j] != 0); (t313[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t321[j] != 0); (t313[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t322[j] as u16); (t313[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t323[j]); }
				let t324: R<1>;
				let t325 = bits(&t312);
				if t325.count_ones() <= 2 {
					let t326 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
					let mut t327 = [0u32; 8];
					let mut t328 = t325;
					while t328 != 0 {
						let j = t328.trailing_zeros() as usize;
						t328 &= t328 - 1;
						let t329: *const u8 = ((t313.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t330 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t329, (t326[8 + j] as u64) << 32 | t326[j] as u64);
						t327[j] = vgetq_lane_u32::<0>(t330[0]);
					}
					t324 = core::mem::transmute::<[u32; 8], R<1>>(t327);
				} else {
					t324 = ib1927813117edc68(l, lid0, t312, t17.as_ptr(), t313.as_ptr() as *const u8, 0u32, x34);
				}
				x56 = t324;
				let t331: R<1> = R([vcneq_u32(x56[0], t21[0])]);
				let t332 = splat(x24);
				let t333: R<1> = R([vaddq_u32(t332[0], x43[0])]);
				let t334: R<1> = R([vaddq_u32(t333[0], x41_0[0])]);
				let t335: R<1> = R([vcltq_u32(x56[0], t334[0])]);
				let t336: R<1> = R([vandq_u32(t331[0], t335[0])]);
				let mut t337 = Z1;
				let t338: R<1> = R([vandq_u32(t312[0], t336[0])]);
				let t339: R<1> = R([vbicq_u32(t312[0], t336[0])]);
				{
					t337 = R([vbslq_u32(t338[0], x56[0], t337[0])]);
				}
				{
					t337 = R([vbslq_u32(t339[0], t298[0], t337[0])]);
				}
				x55 = R([vbslq_u32(t312[0], t337[0], x55[0])]);
			}
			let t340: R<1> = R([vbicq_u32(t308[0], t311[0])]);
			if any(&t340) {
				let t341: R<1> = R([vandq_u32(t340[0], x39[0])]);
				{
					x55 = R([vbslq_u32(t341[0], x47[0], x55[0])]);
				}
				let t342: R<1> = R([vbicq_u32(t340[0], x39[0])]);
				if any(&t342) {
					let t343: R<1> = R([vandq_u32(t342[0], x36[0])]);
					if any(&t343) {
						let t344 = ix_on(t343, x37);
						let t345 = x28 as *const u32;
						let mut t346 = Z1;
						let t347 = words1(t344);
						t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
						x55 = R([vbslq_u32(t343[0], t346[0], x55[0])]);
					}
				}
			}
			let t348 = words1(x33_28);
			stj_u32(t308, x55, |j| (x17 as *mut u8).add(t348[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t31);
		let t349: R<1> = R([vandq_u32(t31[0], live[0])]);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t350 = iota(x9);
		let t351 = Z1;
		let t352: R<1> = R([vceqq_u32(t350[0], t351[0])]);
		let t353: R<1> = R([vandq_u32(live[0], t352[0])]);
		{
			if any(&t353) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x20))); }
		}
	}
}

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

/// `wv_run_bucket`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bff1e80e7524d9d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 120);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i520f3b4e29864296(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 120);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 8], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = ie232e1752731a2fa(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 8], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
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

/// `wv_run_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e0e91a5e9b09ad7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<2>, x5: R<1>, mut x6: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z1; 6];
	let [mut x9, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie8a6bfc112ec349b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		res = R([vbslq_u32(t1[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t2 = Z1;
		x7 = t2;
		x8 = i583660663cc179cc(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vceqq_u32(x8[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			res = R([vbslq_u32(t5[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 120);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 120);
			let t11: R<2>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
				let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t18 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[8 + j] = (t19 >> 32) as u32;
				}
				t11 = core::mem::transmute::<[u32; 16], R<2>>(t15);
			} else {
				t11 = i47e8eb63fcaf4db5(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<1>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t21 = i6cd760f636978dbc(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = R([vsubq_u32(t21[0], t27[0])]);
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30: R<2>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				t30 = i69fd804c4ed87f4a(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<1> = R([x8[0]]);
			let t39 = x9 + cat_w(t38, Z1);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x13[0], t2[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let mut t42 = Z1;
				x14 = R([vsubq_u32(x13[0], t27[0])]);
				x15 = i29677c6a69bb7984(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43: R<1> = R([vandq_u32(t40[0], x15[0])]);
				{
					i7055dc65d8783df3(l, lid0, t43, x12, 1u32);
				}
				let t44: R<1>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					t44 = i1c16358baa90b734(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t51[0]))]);
				let t53: R<1> = R([vandq_u32(t40[0], t52[0])]);
				if any(&t53) {
					t42 = R([vorrq_u32(t42[0], t53[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t40[0], live[0]), t42[0])]);
				if any(&t54) {
					let t55: R<1>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 8];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t60 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = core::mem::transmute::<[u32; 8], R<1>>(t57);
					} else {
						t55 = ib2e134314fc8d6d6(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61: R<1> = R([vandq_u32(t54[0], t55[0])]);
					let mut t62: R<1> = t55;
					if any(&t61) {
						let t63: R<2>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
							let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
							let mut t68 = [0u32; 16];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[8 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 16], R<2>>(t68);
						} else {
							t63 = ida10d64194e4ab8c(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t72, 120);
						let t74: R<1> = R([t73[0]]);
						let t75 = lt64s(cat_w(t74, Z1), t63);
						t62 = R([vbslq_u32(t61[0], t75[0], t62[0])]);
					}
					let t76: R<1> = R([vandq_u32(t54[0], t62[0])]);
					if any(&t76) {
						t42 = R([vorrq_u32(t42[0], t76[0])]);
					}
					let t77: R<1> = R([vbicq_u32(vandq_u32(t54[0], live[0]), t42[0])]);
					if any(&t77) {
						let t78 = ifa6c6b4f14eec84b(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79: R<1> = R([vmvnq_u32(t78[0])]);
						let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
						if any(&t80) {
							t42 = R([vorrq_u32(t42[0], t80[0])]);
						}
						let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t42[0])]);
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83: R<1> = R([vorrq_u32(x14[0], t82[0])]);
							let t84: R<1>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t87 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
								let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
								let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t91 = [0u32; 8];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t86[j], t87[j], 1i32, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = core::mem::transmute::<[u32; 8], R<1>>(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = i3015b217bd946d00(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = R([vbslq_u32(t81[0], t84[0], x6[0])]);
							if x3 {
								res = R([vbslq_u32(t81[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t81[0])]);
							}
						}
					}
				}
				let t95: R<1> = R([vandq_u32(t40[0], live[0])]);
				if any(&t95) {
					let t96: R<1> = R([vsubq_u32(x13[0], t27[0])]);
					let t97 = splat(4u32);
					let t98: R<1> = R([vmulq_u32(t97[0], t96[0])]);
					let t99: R<1> = R([vaddq_u32(x7[0], t98[0])]);
					let t100: R<1> = R([t99[0]]);
					let t101 = x9 + cat_w(t100, Z1);
					let t102 = lda_u32(t101, t95);
					x13 = R([vbslq_u32(t95[0], t102[0], x13[0])]);
				}
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

