//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i589fc4d8f9d9ca1e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(480u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = if83e63b7e7b3a54c(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37: R<1> = R([vandq_u32(t28[0], t36[0])]);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t37[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t37[0])]);
			}
			let t39: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t41: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t41[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t41[0])]);
		}
	}
	if any(&live) {
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t47 = [0u32; 32];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t45[16 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, x2, t46[j]);
				let t50: u64 = t49 as usize as u64;
				t47[j] = t50 as u32;
				t47[16 + j] = (t50 >> 32) as u32;
			}
			t43 = core::mem::transmute::<[u32; 32], R<2>>(t47);
		} else {
			t43 = i60db4647eb154cc9(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t51 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x13);
			let t54: R<1> = R([vcltq_u32(t53[0], x6[0])]);
			t52 = R([vandq_u32(t52[0], t54[0])]);
			if !any(&t52) { break; }
			let t55: R<2>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t59 = [0u32; 32];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x13);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[16 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 32], R<2>>(t59);
			} else {
				let t63 = splat(x13);
				t55 = ida10d64194e4ab8c(l, lid0, t52, x12, x7, t63);
			}
			let t64 = iota(x5i);
			let t65 = ix_on(t52, t64);
			let t66 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t65, 128);
			let t67 = ne64(t55, t66);
			let t68: R<1> = R([vandq_u32(t52[0], t67[0])]);
			{
				let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t68[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], t68[0])]);
			}
			let t70: R<1> = R([vandq_u32(t52[0], live[0])]);
			let t71 = x13;
			x13 = x13.wrapping_add(1u32);
			t52 = R([vandq_u32(t52[0], live[0])]);
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t72[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `src_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58dd4affcfa3fd18(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t1: R<1> = R([vaddq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x3 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = i62c97adfb9eeeb23(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `merge_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58f07a0ad3942f08(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6399917cc34b4fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6399917cc34b4fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_clz64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5923df5ac12442c6(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).leading_zeros() as u64) as u32;
	return res;
}

/// `ch_negates_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5964bd03f8a12d12(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = i64636761eb6ea6c8(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `ukl_sg_shuffle`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i598495a9c52a294f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(15u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2 = bits(&live);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(t1);
	let mut t5 = [0u32; 16];
	for j in 0..16 { let v: u32 = match Some(t4[j] as usize & 15) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = core::mem::transmute::<[u32; 16], R<1>>(t5);
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59910934b130bc4e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i232915115eac4db6(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<2>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 32];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = ibda2be0d5585d43e(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[16 + j] = (t7 >> 32) as u32;
	}
	t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
	x5 = R([t2[0]]);
	let t8 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = R([vaddq_u32(t9[0], x5[0])]);
	return res;
}

/// `consolidate_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59985c46bed767fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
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
		let t30 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t31 = i8529fe52b165be2c(l, lid0, live, t29, t15.as_ptr(), t30);
		i1db7c5ba0685cdba(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t31.as_ptr(), 3u32, arg5);
		let t32 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t32) {
			let t33 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			i4989127975b19780(l, lid0, live, x17, t33.as_ptr(), arg5);
		}
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			i584787ac85ad510d(l, lid0, live, t15.as_ptr(), x17, t35.as_ptr(), arg5);
		}
	}
}

/// `change_rows_change_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c04701d726f37d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4ce8aae76d67fdb1(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4ce8aae76d67fdb1(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c15114f03ac938(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		let t0: u32;
		if ((x1) < (8u32)) {
			t0 = x1;
		} else {
			t0 = 8u32;
		}
		if !(x4 < t0) { break; }
		let mut t1: bool = x3;
		if !t1 {
			t1 = ((x0.wrapping_add((48u32.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32) == x2;
		}
		x3 = t1;
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t3: u32;
	if !(x3) {
		t3 = 2u32;
	} else {
		let t4: u32;
		if (((((x0.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (0u32)) {
			t4 = 1u32;
		} else {
			t4 = 0u32;
		}
		t3 = t4;
	}
	res = t3;
	return res;
}

/// `state_has`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c1c94c409d5a83(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i2ba343944903b437(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = R([vcneq_u32(t0[0], t1[0])]);
	return res;
}

/// `claim`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c3730dd6eb9d73(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x5[0], x3[0])]);
		let t3 = splat(1u32);
		let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
		let t5: R<1> = R([vsubq_u32(x3[0], t3[0])]);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		x6 = R([vandq_u32(t4[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t7, Z1) + cat_w(t8, Z1);
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vaddq_u32(x6[0], x2[0])]);
			let t16 = splat64(x4 as usize as u64);
			x7 = i7de927e637aaac8c(l, lid0, t14, t16, x5, t15);
			let t17: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			{
				res = R([vbslq_u32(t18[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			let t19: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `wv_terms_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59cd80ad08d379e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
	let mut x2: bool = false;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	x3 = 1i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < 8u32) { break; }
		let t0: u32;
		if x2 {
			t0 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t0 = 0u32;
		}
		if ((((x1.wrapping_add((((384u32).wrapping_add((8u32).wrapping_mul(x4))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(t0)) < ((x1.wrapping_add(((((384u32).wrapping_add((8u32).wrapping_mul(x4))).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned())) {
			x3 = 0i32 != 0;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t2: bool = (x1.wrapping_add(352usize) as *const u32).read_unaligned() == 1u32;
	if !t2 {
		t2 = x3;
	}
	let t3: u32;
	if t2 {
		t3 = (x0.wrapping_add(536usize) as *const u32).read_unaligned();
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `clif_rel_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59cdcb0c9f4abee9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i3475f7f6d2f9e02d(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sk_page_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59dd0bb06de017a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_sub((x0.wrapping_add(24usize) as *const i64).read_unaligned());
	let mut t0: bool = x1 >= (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if t0 {
		t0 = x2 >= 0i64;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x2 < 4096i64;
	}
	let t2: u32;
	if t1 {
		t2 = x2 as u32;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `ch_before`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a57ff17ddeab67d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = lt64s(x0, x2);
	let t1 = eq64(x0, x2);
	let t2 = lt64s(x1, x3);
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	res = R([vorrq_u32(t0[0], t3[0])]);
	return res;
}

/// `ukl_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8e63d4f8652547(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `merge_xpasses_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a94bb9660a7809d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aa00a19c3fbfef0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 56u64 as u32);
	res = R([t0[0]]);
	return res;
}

/// `wv_hole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac83b123c673d8f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) {
	let mut x4: u32 = 0;
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x2 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x3 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t0);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = 4294967295u32;
		} else {
			t4 = 0u32;
		}
		let t5 = splat(4u32.wrapping_mul(x4));
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = x0 + cat_w(t7, Z1);
		let t9 = splat(t4);
		sta_u32(t8, t1, t9);
		let t10: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `sk_varint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ad7abb50c6bcaf2(l: &Launch, lid0: u32, x0: *const u8) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u8 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x1 = 0u64;
	x2 = 0u32;
	't0: loop {
		if !(x2 < 64u32) { break; }
		x3 = i0f21845251b93e01(l, lid0, x0);
		x1 = x1 | (((x3 as u32) & 127u32) as u64).wrapping_shl((x2 as u64) as u32);
		if ((((((x3) as u32)) & (128u32))) == (0u32)) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
	res = 0u64;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b1c99225d1588e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i98735690a6c407b9(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b370a2295c6d43c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i815b680a5681f277(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i815b680a5681f277(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b939061065d5392(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
	let t1 = i094ffa6fb960e195(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
		t2 = id46bae68a696b38f(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `semi_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b9a9f920575ffc2(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z1; 25];
	let [mut x26, mut x42] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iba981afb3b278e7a(l, lid0, splat(u32::MAX), arg2);
	let t1 = i4ecaf2ebb6448d25(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = i43d14417e5c076d2(l, lid0, arg0, t0.as_ptr());
	let t6 = i43d14417e5c076d2(l, lid0, arg0, t1.as_ptr());
	let t7: u32;
	if x12 {
		t7 = (t5.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t8: bool = x2;
	if t8 {
		let mut t9: bool = x13;
		if !t9 {
			let mut t10: bool = x12;
			if t10 {
				t10 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
			}
			t9 = t10;
		}
		t8 = t9;
	}
	let t11: u32;
	if t8 {
		t11 = (t6.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t11 = 0u32;
	}
	x17 = t11;
	let mut t12: bool = x12;
	if t12 {
		t12 = x2;
	}
	let mut t13: bool = t12;
	if t13 {
		t13 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
	}
	x18 = t13;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t14 = Z1;
	x20 = t14;
	x21 = t14;
	x22 = x6;
	loop {
		let t15 = iota(x22);
		let t16 = splat(x16);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		if !all(&t17) { break; }
		x24 = i5e630795aeaffab3(l, lid0, splat(u32::MAX), arg0, t5.as_ptr(), t15);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x24[0], t18[0])]);
		let mut t20: R<1> = t19;
		if any(&t19) {
			let t21 = i458e7ba7fa1ea618(l, lid0, t19, arg0, arg2, x2, x24, &mut x23);
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
			t20 = R([vbslq_u32(t19[0], t23[0], t20[0])]);
		}
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t20[0])]);
		{
			let t26 = splat(1u32);
			t24 = R([vbslq_u32(t20[0], t26[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t14[0], t24[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t24[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let mut t27 = live;
	loop {
		let t28 = iota(x22);
		let t29 = splat(x16);
		let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
		t27 = R([vandq_u32(t27[0], t30[0])]);
		if !any(&t27) { break; }
		x24 = i5e630795aeaffab3(l, lid0, t27, arg0, t5.as_ptr(), t28);
		let t31 = splat(4294967295u32);
		let t32: R<1> = R([vcneq_u32(x24[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(t27[0], t32[0])]);
		let mut t34: R<1> = t32;
		if any(&t33) {
			let t35 = i458e7ba7fa1ea618(l, lid0, t33, arg0, arg2, x2, x24, &mut x23);
			let t36 = splat(0i32 as u32);
			let t37: R<1> = R([vcneq_u32(t35[0], t36[0])]);
			t34 = R([vbslq_u32(t33[0], t37[0], t34[0])]);
		}
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t27[0], t34[0])]);
		let t40: R<1> = R([vbicq_u32(t27[0], t34[0])]);
		{
			let t41 = splat(1u32);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], t14[0], t38[0])]);
		}
		let t42: R<1> = R([vaddq_u32(x20[0], t38[0])]);
		x20 = R([vbslq_u32(t27[0], t42[0], x20[0])]);
		let t43: R<1> = R([vandq_u32(t27[0], live[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let t44 = iota(x6);
	x25 = t44;
	let mut t45 = live;
	loop {
		let t46 = splat(x17);
		let t47: R<1> = R([vcltq_u32(x25[0], t46[0])]);
		t45 = R([vandq_u32(t45[0], t47[0])]);
		if !any(&t45) { break; }
		let mut t48 = Z1;
		let t49 = t6.as_ptr();
		let t50 = t1.as_ptr();
		let t51 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i67e898a8475f362d(l, lid0, t45, arg0, t49, t50, t51, x25, &mut x26);
		let t52 = splat(0i32 as u32);
		let t53: R<1> = R([vceqq_u32(x27[0], t52[0])]);
		let t54: R<1> = R([vandq_u32(t45[0], t53[0])]);
		if any(&t54) {
			t48 = R([vorrq_u32(t48[0], t54[0])]);
		}
		let t55: R<1> = R([vbicq_u32(vandq_u32(t45[0], live[0]), t48[0])]);
		if any(&t55) {
			let t56: u32;
			if x13 {
				t56 = 1u32;
			} else {
				t56 = 0u32;
			}
			let t57 = splat(t56);
			let t58: R<1> = R([vaddq_u32(x21[0], t57[0])]);
			x21 = R([vbslq_u32(t55[0], t58[0], x21[0])]);
			if x18 {
				let t59 = i253df20405956021(l, lid0, t55, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t52, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
				let t60: R<1> = R([vaddq_u32(x20[0], t59[0])]);
				x20 = R([vbslq_u32(t55[0], t60[0], x20[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t45[0], live[0])]);
		let t62 = splat(x7);
		let t63: R<1> = R([vaddq_u32(x25[0], t62[0])]);
		x25 = R([vbslq_u32(t61[0], t63[0], x25[0])]);
	}
	let t64 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t64);
	let t65 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t65);
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t66: R<1> = R([vceqq_u32(t44[0], t14[0])]);
		let t67: R<1> = R([vandq_u32(live[0], t66[0])]);
		{
			let t68: R<1>;
			if x12 {
				let t69 = splat64(x3 as usize as u64);
				t68 = i5867f467bf142651(l, lid0, t67, t69, x20);
			} else {
				t68 = splat(4294967295u32);
			}
			let t70 = bits(&t67);
			if t70 != 0 {
			    let j = 31 - t70.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t68)[j]);
			}
			let t71: R<1>;
			if x13 {
				let t72 = splat64(x5 as usize as u64);
				t71 = i5867f467bf142651(l, lid0, t67, t72, x21);
			} else {
				t71 = splat(4294967295u32);
			}
			let t73 = bits(&t67);
			if t73 != 0 {
			    let j = 31 - t73.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t71)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t14;
	x31 = t14;
	x32 = t14;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t74 = splat(4294967295u32);
		x35 = t74;
		let t75 = iota(x34);
		let t76 = splat(x16);
		let t77: R<1> = R([vcltq_u32(t75[0], t76[0])]);
		let mut t78 = Z1;
		let t79: R<1> = R([vmvnq_u32(t77[0])]);
		if any(&t77) {
			let t80 = i5e630795aeaffab3(l, lid0, t77, arg0, t5.as_ptr(), t75);
			t78 = R([vbslq_u32(t77[0], t80[0], t78[0])]);
		}
		{
			t78 = R([vbslq_u32(t79[0], t74[0], t78[0])]);
		}
		x36 = t78;
		let t81: R<1> = R([vcneq_u32(x36[0], t74[0])]);
		let mut t82 = Z1;
		let t83: R<1> = R([vmvnq_u32(t81[0])]);
		if any(&t81) {
			let t84 = i458e7ba7fa1ea618(l, lid0, t81, arg0, arg2, x2, x36, &mut x35);
			t82 = R([vbslq_u32(t81[0], t84[0], t82[0])]);
		}
		{
			let t85 = splat(0i32 as u32);
			t82 = R([vbslq_u32(t83[0], t85[0], t82[0])]);
		}
		x37 = t82;
		let t86 = splat(0i32 as u32);
		let t87: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let mut t88 = Z1;
		let t89: R<1> = R([vmvnq_u32(t87[0])]);
		{
			let t90 = splat(1u32);
			t88 = R([vbslq_u32(t87[0], t90[0], t88[0])]);
		}
		{
			t88 = R([vbslq_u32(t89[0], t14[0], t88[0])]);
		}
		let t91 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t88, x6, x7, arg8);
		let t92 = iota(0u32);
		x38_0 = ld_u32((t91.as_ptr() as *const u8) as *const u8, t92, 8);
		x38_4 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t93: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let t94 = splat(x19);
		let t95: R<1> = R([vceqq_u32(x37[0], t94[0])]);
		let t96: R<1> = R([vandq_u32(t93[0], t95[0])]);
		let mut t97 = Z1;
		let t98: R<1> = R([vmvnq_u32(t96[0])]);
		{
			let t99 = splat(1u32);
			t97 = R([vbslq_u32(t96[0], t99[0], t97[0])]);
		}
		{
			t97 = R([vbslq_u32(t98[0], t14[0], t97[0])]);
		}
		let t100 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t97, x6, x7, arg8);
		x39_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t92, 8);
		x39_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t101: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let t102 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t103: R<1> = R([vandq_u32(t101[0], t102[0])]);
		if any(&t103) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t104 = splat(x28);
				let t105: R<1> = R([vaddq_u32(t104[0], x30[0])]);
				let t106: R<1> = R([vaddq_u32(t105[0], x38_0[0])]);
				let t107 = splat64(arg0 as usize as u64);
				let t108 = splat(x40);
				let t109 = i35c2d45e0abb7129(l, lid0, t103, t107, x35, x36, t108);
				let t110 = bits(&t103);
				if t110.count_ones() <= 2 {
					let t111 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let t112 = core::mem::transmute::<R<2>, [u32; 32]>(t109);
					let mut t113 = t110;
					while t113 != 0 {
						let j = t113.trailing_zeros() as usize;
						t113 &= t113 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t111[j], x40, ((t112[16 + j] as u64) << 32 | t112[j] as u64) as i64);
					}
				} else {
					let t114 = splat64(x3 as usize as u64);
					let t115 = splat(x40);
					ib268247b768f5e80(l, lid0, t103, t114, t106, t115, t109);
				}
				let t116 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t117 = splat(x28);
			let t118: R<1> = R([vaddq_u32(t117[0], x30[0])]);
			let t119: R<1> = R([vaddq_u32(t118[0], x38_0[0])]);
			let t120 = splat64(x3 as usize as u64);
			i84f4132c5a021e4d(l, lid0, t103, t120, t119, x37);
		}
		let t121: R<1> = R([vcneq_u32(x37[0], t86[0])]);
		let t122 = splat(x19);
		let t123: R<1> = R([vceqq_u32(x37[0], t122[0])]);
		let t124: R<1> = R([vandq_u32(t121[0], t123[0])]);
		if any(&t124) {
			let t125: R<1> = R([vaddq_u32(x31[0], x39_0[0])]);
			let t126 = splat64(arg0 as usize as u64);
			let t127 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t128 = i35c2d45e0abb7129(l, lid0, t124, t126, x35, x36, t127);
			let t129 = bits(&t124);
			if t129.count_ones() <= 2 {
				let t130 = core::mem::transmute::<R<1>, [u32; 16]>(t125);
				let t131 = core::mem::transmute::<R<2>, [u32; 32]>(t128);
				let mut t132 = t129;
				while t132 != 0 {
					let j = t132.trailing_zeros() as usize;
					t132 &= t132 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x4, t130[j], ((t131[16 + j] as u64) << 32 | t131[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, t124, x4, t125, t128);
			}
		}
		x30 = R([vaddq_u32(x30[0], x38_4[0])]);
		x31 = R([vaddq_u32(x31[0], x39_4[0])]);
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		if !(x41 < x17) { break; }
		x42 = splat64(0i64 as u64);
		let t133 = iota(x6.wrapping_add(x41));
		let t134 = splat(u32::MAX);
		let t135 = t6.as_ptr();
		let t136 = t1.as_ptr();
		let t137 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i67e898a8475f362d(l, lid0, t134, arg0, t135, t136, t137, t133, &mut x42);
		let t138 = splat(1i32 as u32);
		let t139: R<1> = R([vceqq_u32(x43[0], t138[0])]);
		let t140: R<1> = R([vshrq_n_u32::<31>(t139[0])]);
		let t141 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t142: R<1> = R([vcneq_u32(t140[0], t141[0])]);
		let mut t143 = Z1;
		let t144: R<1> = R([vmvnq_u32(t142[0])]);
		{
			t143 = R([vbslq_u32(t142[0], t138[0], t143[0])]);
		}
		{
			let t145 = splat((-1i32) as u32);
			t143 = R([vbslq_u32(t144[0], t145[0], t143[0])]);
		}
		x44 = t143;
		let t146 = splat(0i32 as u32);
		let t147: R<1> = R([vcneq_u32(x43[0], t146[0])]);
		let t148: R<1> = R([vandq_u32(vdupq_n_u32(if x18 { u32::MAX } else { 0 }), t147[0])]);
		let mut t149 = Z1;
		let t150: R<1> = R([vmvnq_u32(t148[0])]);
		if any(&t148) {
			let t151 = iefa3dd70ba38adda(l, lid0, t148, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
			t149 = R([vbslq_u32(t148[0], t151[0], t149[0])]);
		}
		{
			t149 = R([vbslq_u32(t150[0], t14[0], t149[0])]);
		}
		x45 = t149;
		let t152: R<1> = R([vcneq_u32(x43[0], t146[0])]);
		let t153: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t152[0])]);
		let mut t154 = Z1;
		let t155: R<1> = R([vmvnq_u32(t153[0])]);
		{
			let t156 = splat(1u32);
			t154 = R([vbslq_u32(t153[0], t156[0], t154[0])]);
		}
		{
			t154 = R([vbslq_u32(t155[0], t14[0], t154[0])]);
		}
		let t157 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t154, x6, x7, arg8);
		let t158 = iota(0u32);
		x46_0 = ld_u32((t157.as_ptr() as *const u8) as *const u8, t158, 8);
		x46_4 = ld_u32((t157.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t159 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t159.as_ptr() as *const u8) as *const u8, t158, 8);
		x47_4 = ld_u32((t159.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t160 = splat(x19);
		let t161: R<1> = R([vceqq_u32(x44[0], t160[0])]);
		let mut t162 = Z1;
		let t163: R<1> = R([vmvnq_u32(t161[0])]);
		{
			t162 = R([vbslq_u32(t161[0], x45[0], t162[0])]);
		}
		{
			t162 = R([vbslq_u32(t163[0], t14[0], t162[0])]);
		}
		let t164 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t162, x6, x7, arg8);
		x48_0 = ld_u32((t164.as_ptr() as *const u8) as *const u8, t158, 8);
		x48_4 = ld_u32((t164.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t165: R<1> = R([vcneq_u32(x43[0], t146[0])]);
		let t166: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t165[0])]);
		let t167 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t168: R<1> = R([vandq_u32(t166[0], t167[0])]);
		{
			let t169 = splat(x29);
			let t170: R<1> = R([vaddq_u32(t169[0], x32[0])]);
			let t171: R<1> = R([vaddq_u32(t170[0], x46_0[0])]);
			let t172 = bits(&t168);
			if t172.count_ones() <= 2 {
				let t173 = core::mem::transmute::<R<1>, [u32; 16]>(t171);
				let t174 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
				let mut t175 = t172;
				while t175 != 0 {
					let j = t175.trailing_zeros() as usize;
					t175 &= t175 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t173[j], 0u32, ((t174[16 + j] as u64) << 32 | t174[j] as u64) as i64);
				}
			} else {
				let t176 = splat64(x5 as usize as u64);
				ib268247b768f5e80(l, lid0, t168, t176, t171, t14, x42);
			}
			let t177 = splat(x29);
			let t178: R<1> = R([vaddq_u32(t177[0], x32[0])]);
			let t179: R<1> = R([vaddq_u32(t178[0], x46_0[0])]);
			let t180 = splat64(x5 as usize as u64);
			i84f4132c5a021e4d(l, lid0, t168, t180, t179, x43);
		}
		let t181: R<1> = R([vcneq_u32(x45[0], t14[0])]);
		if any(&t181) {
			let t182: *const u8;
			if ((x28) != (4294967295u32)) {
				t182 = x3;
			} else {
				t182 = 0u64 as u64 as usize as *const u8;
			}
			let t183 = splat(x28);
			let t184: R<1> = R([vaddq_u32(t183[0], x30[0])]);
			let t185: R<1> = R([vaddq_u32(t184[0], x47_0[0])]);
			let t186: R<1> = R([vaddq_u32(x31[0], x48_0[0])]);
			let t187 = iefa3dd70ba38adda(l, lid0, t181, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t182, t185, x4, t186, x19);
		}
		x32 = R([vaddq_u32(x32[0], x46_4[0])]);
		x30 = R([vaddq_u32(x30[0], x47_4[0])]);
		x31 = R([vaddq_u32(x31[0], x48_4[0])]);
		x41 = x41.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t188 = id9771dc483978ae8(l, lid0, x4, x31, x6, x7, arg8);
}

/// `seq_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bbb94840f076e1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ie943971df8d11813(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = i9be79de6207788fc(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `clif_col_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c06cd8fdc5c23b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i5923df5ac12442c6(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c23d1198a47a3cf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i4c39b7ff97783366(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca1addfe31db917(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x0, x1);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca82f96c6fdc2bd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 184);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 184);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 184);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i4506ff4cce5525ff(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 184);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cb166073503a85f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(480u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = id8a4dd1dda260abf(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t34 = ne64(t32, (*x5)[t33]);
			let t35: R<1> = R([vandq_u32(t28[0], t34[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t38 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t39: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t39) {
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
	}
	if any(&live) {
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t45 = [0u32; 32];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, x2, t44[j]);
				let t48: u64 = t47 as usize as u64;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = i60db4647eb154cc9(l, lid0, live, x0, x2, x3);
		}
		x12 = t41;
		let t49 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t50 = live;
		loop {
			let t51 = splat(x13);
			let t52: R<1> = R([vcltq_u32(t51[0], x6[0])]);
			t50 = R([vandq_u32(t50[0], t52[0])]);
			if !any(&t50) { break; }
			let t53: R<2>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t57 = [0u32; 32];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t55[16 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], x13);
					let t60: u64 = t59 as u64;
					t57[j] = t60 as u32;
					t57[16 + j] = (t60 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 32], R<2>>(t57);
			} else {
				let t61 = splat(x13);
				t53 = ida10d64194e4ab8c(l, lid0, t50, x12, x7, t61);
			}
			let t62 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t63 = ne64(t53, (*x5)[t62]);
			let t64: R<1> = R([vandq_u32(t50[0], t63[0])]);
			{
				let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t64[0], t65[0], res[0])]);
				live = R([vbicq_u32(live[0], t64[0])]);
			}
			let t66: R<1> = R([vandq_u32(t50[0], live[0])]);
			let t67 = x13;
			x13 = x13.wrapping_add(1u32);
			t50 = R([vandq_u32(t50[0], live[0])]);
		}
		if any(&live) {
			let t68 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `probe_order`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cd22327c79c12d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z1; 17];
	let [mut x2, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..16 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<1> = R([vld1q_u32(t6xl.as_ptr().add(0))]);
	let t8: R<1> = R([vld1q_u32(t6xh.as_ptr().add(0))]);
	let t9 = cat_w(t7, t8);
	x3 = R([t9[0]]);
	let t10 = splat(40u32);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x4 = ia794f45399d118eb(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
	x5 = ia794f45399d118eb(l, lid0, live, x2, t13);
	let t14: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	let t15 = i9b1c3f4b861184ea(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(168u64);
	sta_u32(t16, live, t15);
	let t17 = Z1;
	x6 = t17;
	x7 = x4;
	let t18: R<1> = R([vcneq_u32(x5[0], t17[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vaddq_u32(x3[0], t12[0])]);
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(t20);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t21 = i9b1c3f4b861184ea(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29: R<1> = R([vcltq_u32(x9[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let mut t31: R<1> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
				let t34: R<1> = R([vaddq_u32(x8[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x2 + cat_w(t35, Z1);
				let t37 = lda_u64(t36, t30);
				let t38: R<2>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t41 = [0u32; 32];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t40[16 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[16 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 32], R<2>>(t41);
				} else {
					t38 = i238eace50ba912d6(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = R([vbslq_u32(t30[0], t45[0], t31[0])]);
			}
			t28 = R([vandq_u32(t28[0], t31[0])]);
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t28[0])]);
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48: R<1> = R([vcltq_u32(x10[0], x5[0])]);
			let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52: R<1> = R([vmulq_u32(t51[0], x10[0])]);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				let t54: R<1> = R([t53[0]]);
				let t55 = x2 + cat_w(t54, Z1);
				let t56 = lda_u64(t55, t49);
				let t57: R<2>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t60 = [0u32; 32];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[16 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t60);
				} else {
					t57 = i238eace50ba912d6(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = R([vbslq_u32(t49[0], t64[0], t50[0])]);
			}
			t47 = R([vandq_u32(t47[0], t50[0])]);
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = R([vsubq_u32(x10[0], t47[0])]);
		}
		let t66: R<1> = R([vcgtq_u32(x9[0], t17[0])]);
		let mut t67 = Z1;
		let t68: R<1> = R([vandq_u32(t19[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t19[0], t66[0])]);
		{
			let t70 = splat(1u32);
			let t71: R<1> = R([vsubq_u32(x9[0], t70[0])]);
			t67 = R([vbslq_u32(t68[0], t71[0], t67[0])]);
		}
		{
			t67 = R([vbslq_u32(t69[0], t17[0], t67[0])]);
		}
		let t72 = splat(64u32);
		let t73: R<1> = R([vmulq_u32(t67[0], t72[0])]);
		x6 = R([vbslq_u32(t19[0], t73[0], x6[0])]);
		let t74: R<1> = R([vmulq_u32(x10[0], t72[0])]);
		let t75: R<1> = R([vcltq_u32(t74[0], x4[0])]);
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t19[0], t75[0])]);
		let t78: R<1> = R([vbicq_u32(t19[0], t75[0])]);
		{
			let t79: R<1> = R([vmulq_u32(x10[0], t72[0])]);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], x4[0], t76[0])]);
		}
		x7 = R([vbslq_u32(t19[0], t76[0], x7[0])]);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82: R<1> = R([vaddq_u32(x3[0], t81[0])]);
	x12 = ia794f45399d118eb(l, lid0, live, x2, t82);
	let t83: R<1> = R([vcneq_u32(x12[0], t17[0])]);
	let t84 = x0 + splat64(132u64);
	let t85 = lda_u32(t84, live);
	let t86: R<1> = R([vcgeq_u32(t85[0], x11[0])]);
	let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
	let t88: R<1> = R([vandq_u32(live[0], t87[0])]);
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91: R<1> = R([vcltq_u32(t90[0], x11[0])]);
			t89 = R([vandq_u32(t89[0], t91[0])]);
			if !any(&t89) { break; }
			let t92: R<2>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t95 = [0u32; 32];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t94[16 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[16 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 32], R<2>>(t95);
			} else {
				t92 = i238eace50ba912d6(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t100[r], x13[r])));
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103: R<1> = R([vaddq_u32(x3[0], t81[0])]);
		let t104: R<1>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
			let mut t108 = [0u32; 16];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[16 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 16], R<1>>(t108);
		} else {
			t104 = i9b1c3f4b861184ea(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = R([t111[0]]);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z1;
		loop {
			let t114: R<1> = R([vcltq_u32(x18[0], x7[0])]);
			t112 = R([vandq_u32(vbicq_u32(t112[0], t113[0]), t114[0])]);
			if !any(&t112) { break; }
			let t115: R<1> = R([vaddq_u32(x15[0], x18[0])]);
			let t116: R<1> = R([t115[0]]);
			let t117 = x2 + cat_w(t116, Z1);
			let t118 = lda_u8(t117, t112);
			let t119: R<1> = R([vceqq_u32(t118[0], x16[0])]);
			let t120: R<1> = R([vandq_u32(t112[0], t119[0])]);
			let mut t121: R<1> = t119;
			if any(&t120) {
				let t122 = ib452f269ba63a15d(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124: R<1> = R([vceqq_u32(t122[0], t123[0])]);
				t121 = R([vbslq_u32(t120[0], t124[0], t121[0])]);
			}
			let t125: R<1> = R([vandq_u32(t112[0], t121[0])]);
			if any(&t125) {
				x17 = R([vbslq_u32(t125[0], x18[0], x17[0])]);
				t113 = R([vorrq_u32(t113[0], t125[0])]);
			}
			let t126: R<1> = R([vbicq_u32(vandq_u32(t112[0], live[0]), t113[0])]);
			let t127 = splat(1u32);
			let t128: R<1> = R([vaddq_u32(x18[0], t127[0])]);
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130: R<1> = R([vcltq_u32(x17[0], x7[0])]);
		let t131: R<1> = R([vandq_u32(t88[0], t130[0])]);
		{
			let t132 = splat(1u32);
			let t133: R<1> = R([vaddq_u32(x17[0], t132[0])]);
			x19 = R([vbslq_u32(t131[0], t133[0], x19[0])]);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
						let mut x2_j: *const u8 = ((t137[16 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words1(x19);
						t144[j] = x19_j as u32;
						x19 = regs1(t144);
					}
					break;
				}
				let t145: R<1> = R([vcltq_u32(x19[0], x7[0])]);
				let t146: R<1> = R([vaddq_u32(x15[0], x19[0])]);
				let t147: R<1> = R([t146[0]]);
				let t148 = x2 + cat_w(t147, Z1);
				let t149 = lda_u8(t148, t134);
				let t150: R<1> = R([vceqq_u32(t149[0], x16[0])]);
				let t151: R<1> = R([vandq_u32(t145[0], t150[0])]);
				t134 = R([vandq_u32(t134[0], t151[0])]);
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = R([vsubq_u32(x19[0], t134[0])]);
			}
			let mut t153 = t131;
			loop {
				let t154: R<1> = R([vaddq_u32(x17[0], t132[0])]);
				let t155: R<1> = R([vcgtq_u32(x19[0], t154[0])]);
				let t156: R<1> = R([vandq_u32(t153[0], t155[0])]);
				let mut t157: R<1> = t155;
				if any(&t156) {
					let t158: R<1> = R([vsubq_u32(x19[0], t132[0])]);
					let t159 = ib452f269ba63a15d(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161: R<1> = R([vcneq_u32(t159[0], t160[0])]);
					t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
				}
				t153 = R([vandq_u32(t153[0], t157[0])]);
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = R([vaddq_u32(x19[0], t153[0])]);
			}
		}
		let t163 = x0 + splat64(156u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(160u64);
		sta_u32(t164, t88, x19);
		live = R([vbicq_u32(live[0], t88[0])]);
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t165 = R([vandq_u32(t165[0], t166[0])]);
			if !any(&t165) { break; }
			let t167: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x20 = R([vshlq_u32(t167[0], vdupq_n_s32(-1))]);
			let t168 = x0 + splat64(132u64);
			let t169 = lda_u32(t168, t165);
			let t170 = ib452f269ba63a15d(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t170[0]), vreinterpretq_s32_u32(t171[0]))]);
			let t173: R<1> = R([vandq_u32(t165[0], t172[0])]);
			{
				let t174 = splat(1u32);
				let t175: R<1> = R([vaddq_u32(x20[0], t174[0])]);
				x6 = R([vbslq_u32(t173[0], t175[0], x6[0])]);
			}
			let t176: R<1> = R([vbicq_u32(t165[0], t172[0])]);
			{
				x7 = R([vbslq_u32(t176[0], x20[0], x7[0])]);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178: R<1> = R([vcltq_u32(x21[0], x4[0])]);
			let t179: R<1> = R([vandq_u32(t177[0], t178[0])]);
			let mut t180: R<1> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(132u64);
				let t182 = lda_u32(t181, t179);
				let t183 = ib452f269ba63a15d(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(156u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(160u64);
		sta_u32(t188, live, x21);
	}
}

/// `probe_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cfdf426c8e07e88(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z1; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	x2 = i24e21c856eda1733(l, lid0, live, t1, x1);
	let t2 = addrs_w(x2, live);
	let t3 = x2 + splat64(432u64);
	let t4: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(432u64 as u64 as usize));
	x3 = t3;
	let t5 = addrs_w(x3, live);
	x4 = 0u32;
	let t6 = x3 + splat64(24u64);
	let t7: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t7[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(x4);
		let t10: R<1> = R([vcltq_u32(t9[0], x5[0])]);
		t8 = R([vandq_u32(t8[0], t10[0])]);
		if !any(&t8) { break; }
		let mut t11 = Z1;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t12 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t13: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t13[j] as *const u8) as *const u8);
		let t14 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t15: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t16 = x3 + splat64(x6 as u64);
		let t17: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add((x6 as u64) as u64 as usize));
		let t18 = ldj_u32(|j| (t17[j] as *const u8) as *const u8);
		let t19 = splat(16u32);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		let t21 = Z1;
		let t22: R<1> = R([vcneq_u32(t20[0], t21[0])]);
		let t23 = x0 + splat64(132u64);
		let t24: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(132u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
		let t28 = ne64(x8, splat64(0u64));
		x9 = R([vandq_u32(t27[0], t28[0])]);
		x10 = 0u32;
		let mut t29 = t8;
		loop {
			let t30 = splat(x10);
			let t31: R<1> = R([vcltq_u32(t30[0], x7[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], x9[0])]);
			t29 = R([vandq_u32(t29[0], t32[0])]);
			if !any(&t29) { break; }
			let t33 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t34: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t35 = ldj_u8(|j| (t34[j] as *const u8) as *const u8);
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t39 = [0u32; 16];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x10);
					t39[j] = t41;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = splat(x10);
				t36 = i046cb95311d890c8(l, lid0, t29, x0, t42);
			}
			let t43: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			x9 = R([vbslq_u32(t29[0], t43[0], x9[0])]);
			let t44: R<1> = R([vandq_u32(t29[0], live[0])]);
			let t45 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t46: R<1> = R([vmvnq_u32(x9[0])]);
		let t47: R<1> = R([vandq_u32(t8[0], t46[0])]);
		if any(&t47) {
			t11 = R([vorrq_u32(t11[0], t47[0])]);
		}
		let t48: R<1> = R([vbicq_u32(vandq_u32(t8[0], live[0]), t11[0])]);
		if any(&t48) {
			let t49: R<2>;
			let t50 = bits(&t48);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t52 = [0u32; 32];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, 0u32);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				t49 = i238eace50ba912d6(l, lid0, t48, x0, 0u32);
			}
			x11 = t49;
			let t56 = x0 + splat64(132u64);
			let t57: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(132u64 as u64 as usize));
			let t58 = ldj_u32(|j| (t57[j] as *const u8) as *const u8);
			let t59 = splat(1u32);
			let t60: R<1> = R([vcgtq_u32(t58[0], t59[0])]);
			let t61: R<1> = R([vandq_u32(t48[0], t60[0])]);
			{
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t62 = t61;
				loop {
					let t63 = x0 + splat64(132u64);
					let t64: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(132u64 as u64 as usize));
					let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
					let t66 = splat(x13);
					let t67: R<1> = R([vcltq_u32(t66[0], t65[0])]);
					t62 = R([vandq_u32(t62[0], t67[0])]);
					if !any(&t62) { break; }
					let t68: R<2>;
					let t69 = bits(&t62);
					if t69.count_ones() <= 2 {
						let t70 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
						let mut t71 = [0u32; 32];
						let mut t72 = t69;
						while t72 != 0 {
							let j = t72.trailing_zeros() as usize;
							t72 &= t72 - 1;
							let t73 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t70[16 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8, x13);
							let t74: u64 = t73 as u64;
							t71[j] = t74 as u32;
							t71[16 + j] = (t74 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 32], R<2>>(t71);
					} else {
						t68 = i238eace50ba912d6(l, lid0, t62, x0, x13);
					}
					let t75: R<2>;
					let t76 = bits(&t62);
					if t76.count_ones() <= 2 {
						let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
						let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
						let mut t79 = [0u32; 32];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t77[16 + j] as u64) << 32 | t77[j] as u64, (t78[16 + j] as u64) << 32 | t78[j] as u64);
							let t82: u64 = t81;
							t79[j] = t82 as u32;
							t79[16 + j] = (t82 >> 32) as u32;
						}
						t75 = core::mem::transmute::<[u32; 32], R<2>>(t79);
					} else {
						let t83 = splat64(0u64);
						t75 = i9746db4fcee249a6(l, lid0, t62, t83, 0u32, x12, t68);
					}
					x12 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t75[r], x12[r])));
					let t84: R<1> = R([vandq_u32(t62[0], live[0])]);
					let t85 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t86: R<2>;
				let t87 = bits(&t61);
				if t87.count_ones() <= 2 {
					let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let mut t89 = [0u32; 32];
					let mut t90 = t87;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t88[16 + j] as u64) << 32 | t88[j] as u64, 24301u64);
						let t92: u64 = t91;
						t89[j] = t92 as u32;
						t89[16 + j] = (t92 >> 32) as u32;
					}
					t86 = core::mem::transmute::<[u32; 32], R<2>>(t89);
				} else {
					let t93 = splat64(0u64);
					let t94 = splat64(24301u64);
					t86 = i9746db4fcee249a6(l, lid0, t61, t93, 0u32, x12, t94);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t61[0], t86[r], x11[r])));
			}
			let t95: R<1> = R([x8[0]]);
			let t96: R<2>;
			let t97 = bits(&t48);
			if t97.count_ones() <= 2 {
				let t98 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t99 = [0u32; 32];
				let mut t100 = t97;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = i18bd3816eefd2f18(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t98[16 + j] as u64) << 32 | t98[j] as u64);
					let t102: u64 = t101;
					t99[j] = t102 as u32;
					t99[16 + j] = (t102 >> 32) as u32;
				}
				t96 = core::mem::transmute::<[u32; 32], R<2>>(t99);
			} else {
				t96 = i524dbc1ccc23b93c(l, lid0, t48, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t103: R<1>;
			let t104 = bits(&t48);
			if t104.count_ones() <= 2 {
				let t105 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(t96);
				let mut t108 = [0u32; 16];
				let mut t109 = t104;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = i345e5da101564836(l, lid0, splat(u32::MAX), ((t105[16 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8, t106[j], (t107[16 + j] as u64) << 32 | t107[j] as u64);
					t108[j] = t110;
				}
				t103 = core::mem::transmute::<[u32; 16], R<1>>(t108);
			} else {
				t103 = ia6a0434ca9039142(l, lid0, t48, x2, t95, t96);
			}
			let t111: R<1> = R([vceqq_u32(t103[0], t21[0])]);
			let t112: R<1> = R([vandq_u32(t48[0], t111[0])]);
			{
				let t113 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t112[0], t113[0], res[0])]);
				live = R([vbicq_u32(live[0], t112[0])]);
			}
		}
		let t114: R<1> = R([vandq_u32(t8[0], live[0])]);
		let t115 = x4;
		x4 = x4.wrapping_add(1u32);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
	if any(&live) {
		let t116 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t116[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rows_rel`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d1e6755a9f85b05(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `wv_rfits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d210bf2694433a7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 88);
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
		let t11 = splat(x4);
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
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			let t19 = splat(x4);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 88);
		let t22: R<1> = R([x5[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t32 = [0u32; 32];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[16 + j] = (t35 >> 32) as u32;
				}
				t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
			} else {
				let t36 = splat(x4);
				t28 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 88);
			let t39 = splat(4u32);
			let t40: R<1> = R([vaddq_u32(x5[0], t39[0])]);
			let t41: R<1> = R([t40[0]]);
			let t42 = t38 + cat_w(t41, Z1);
			let t43 = lda_u32(t42, t27);
			let t44: R<1> = R([vshlq_u32(t43[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t45 = splat(255u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47: R<2>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 32];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				t47 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57: R<1> = R([vandq_u32(t27[0], t56[0])]);
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t57[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t57[0])]);
			}
		}
		let t59: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 88);
			let t62: R<1>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t66 = [0u32; 16];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = core::mem::transmute::<[u32; 16], R<1>>(t66);
			} else {
				t62 = i8923314ba697ade8(l, lid0, t59, t61, x5);
			}
			let t69: R<1> = R([vandq_u32(t59[0], t62[0])]);
			let mut t70: R<1> = t62;
			if any(&t69) {
				let t71: R<2>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t75 = [0u32; 32];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[16 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[16 + j] = (t78 >> 32) as u32;
					}
					t71 = core::mem::transmute::<[u32; 32], R<2>>(t75);
				} else {
					let t79 = splat(x4);
					t71 = ida10d64194e4ab8c(l, lid0, t69, x2, x3, t79);
				}
				let t80 = i6f5e1576835501ee(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = R([vbslq_u32(t69[0], t81[0], t70[0])]);
			}
			let t82: R<1> = R([vandq_u32(t59[0], t70[0])]);
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t82[0], t83[0], res[0])]);
				live = R([vbicq_u32(live[0], t82[0])]);
			}
		}
		let t84: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t86[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_bloom_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d5533e93a7a17e1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 304);
	let t3 = iota(x3);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t6, 40);
	x5 = i2e7ff3d92a83bab7(l, lid0, live, t7, x4);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t8, 304);
	x6 = i385733f61a2e9b05(l, lid0, live, t9);
	let t10 = ix_on(live, t5);
	let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t12, 304);
	let mut t14x = [0u32; 16];
	let mut t14y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), t13[r]); }
	for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
	let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
	x7 = i8bb848bdfd77e2ec(l, lid0, live, x2b.wrapping_add(232u64 as usize), x2i, t11, x5, t15);
	let t16 = splat64(0u64);
	let t17 = Z1;
	x8 = i4a2018214846db0e(l, lid0, live, t16, t17, x7);
	let t18 = ix_on(live, t5);
	let t19 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t18, 40);
	let t20: R<1> = R([vmulq_u32(x4[0], x6[0])]);
	let t21 = shr64(x7, 32u64 as u32);
	let t22: R<1> = R([t21[0]]);
	let t23 = splat(1u32);
	let t24: R<1> = R([vsubq_u32(x6[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(t22[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(t20[0], t25[0])]);
	x9 = i76862d642ca070be(l, lid0, live, x1, t19, x6, t26);
	let t27: R<1> = R([x8[0]]);
	let t28 = id910e6ff58564cb1(l, lid0, live, x1, x9, t27);
	let t29 = shr64(x8, 32u64 as u32);
	let t30: R<1> = R([t29[0]]);
	let t31: R<1> = R([vcneq_u32(t30[0], t17[0])]);
	let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
	{
		let t33 = shr64(x8, 32u64 as u32);
		let t34: R<1> = R([t33[0]]);
		let t35 = id910e6ff58564cb1(l, lid0, t32, x1.wrapping_add(4u64 as usize), x9, t34);
	}
}

/// `clif_rows_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dc4dbab765c1694(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = icfa297f5b042d1cb(l, lid0, live, x0, x4, x6);
	let t0: R<2>;
	let t1 = bits(&live);
	let mut t2 = [0u32; 32];
	let mut t3 = t1;
	while t3 != 0 {
		let j = t3.trailing_zeros() as usize;
		t3 &= t3 - 1;
		let t4 = i6e2977ae89456c5b(l, lid0, x0, x8, x7, x5);
		t2[j] = vgetq_lane_u32::<0>(t4[0]);
		t2[16 + j] = vgetq_lane_u32::<0>(t4[1]);
	}
	t0 = core::mem::transmute::<[u32; 32], R<2>>(t2);
	x9 = t0;
	res = x9;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dc8ce34aceed01d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 304);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 304);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 304);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i983dc918b59e626e(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 304);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 304);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dd5b04ed9453936(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = ie645b4b6c0345c91(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_writer`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0933b11dac0683(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 3u32);
	if (((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) != (1610612737u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x6 = i52fcb1c89286f0bd(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t1 = ic1ed42fd1b467e8a(l, lid0, live, x6);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x6[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `intern_hash_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0ae8cd6d6e8ce2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0d692dfd4793cfb8(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e1824d774e8fe7c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = ic2962ed5f06e45c9(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t10 = ic2962ed5f06e45c9(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e202994b1a6b4eb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i62936d87afe5b857(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

