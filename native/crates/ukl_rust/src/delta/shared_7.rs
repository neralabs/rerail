//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cands_of`.
#[inline(never)]
pub(super) unsafe fn i76118ce371601873(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 32] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [[Z; 8]; 5];
	let mut x5_16 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i1bef39072917c230(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i1bef39072917c230(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = [Z; 8];
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = and_r(t1, t3);
		if !any(&t4) { break; }
		let t5 = splat64(arg0 as usize as u64);
		let t6 = i82077382454d6ac7(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = i7af55189104a6a9d(l, lid0, splat(u32::MAX), x5_16);
		let t10 = i37fe9192d745a96a(l, lid0, splat(u32::MAX), x5_16);
		let t11 = sub_r(t9, t10);
		x4 = add_r(x4, t11);
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if a0 == 4294967295u32 { u32::MAX } else { 0 }), t13[r]));
	let mut t14 = [Z; 8];
	let t15 = mvn_r(x2_20);
	{
		let t16: u32;
		if ((x2_8) > (x2_12)) {
			t16 = x2_8;
		} else {
			t16 = x2_12;
		}
		let t17 = splat(t16);
		t14 = bsl_r(x2_20, t17, t14);
	}
	{
		let t18 = splat(x2_12.wrapping_sub(x2_8));
		let t19 = add_r(t18, x4);
		t14 = bsl_r(t15, t19, t14);
	}
	x2_16 = t14;
	let mut t20 = [[0u8; 24]; 32];
	let t21 = words8(x2_16);
	let t22 = words8(x2_20);
	for j in 0..32 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned(t22[j] != 0); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..32 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `reach`.
#[inline(never)]
pub(super) unsafe fn i76669831f2634dac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = and_r(live, t0);
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = [Z; 8];
		let t5 = and_r(live, t3);
		let t6 = bic_r(live, t3);
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: [uint32x4_t; 8] = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = i39c513c2370af15b(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_put`.
#[inline(never)]
pub(super) unsafe fn i7699cd3d2b62b791(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			let t11 = id0666b984849abab(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !any(&t10) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 136);
			let t18 = add64(x2, splat64((x3 as u64).wrapping_mul(8u64)));
			let t19 = lda_u64(t18, t10);
			ia11e265216874895(l, lid0, t10, t15, t17, x3, t19);
			let t20 = and_r(t10, live);
			let t21 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t22 = ix_on(t9, t0);
		let t23 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t22, 136);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t24, 136);
		let t26 = ix_on(t9, t0);
		let t27 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t26, 136);
		i8354c0011105e940(l, lid0, t9, t23, t25, t27);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = t29;
		let t31 = splat(1u32);
		let t32 = add_r(t29, t31);
		let t33 = words8(t0);
		stj_u32(t9, t32, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t33[j] as usize * 136));
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t34, 136);
	let t36 = t35;
	let t37 = splat(1u32);
	let t38 = add_r(t35, t37);
	let t39 = words8(t0);
	stj_u32(live, t38, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t39[j] as usize * 136));
}

/// `sk_clear`.
#[inline(never)]
pub(super) unsafe fn i769e57a0a3b89a76(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	sta_u64(x0, live, t0);
	let t1 = add64(x0, splat64(8u64));
	sta_u64(t1, live, t0);
	let t2 = add64(x0, splat64(16u64));
	sta_u64(t2, live, t0);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t3 = add64(x0, splat64(80u64));
		let t4 = add64(t3, splat64(x1 as u64));
		let t5 = splat(0u8 as u32);
		sta_u8(t4, live, t5);
		let t6 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		let t7 = add64(x0, splat64(336u64));
		let t8 = add64(t7, splat64((x2 as u64).wrapping_mul(4u64)));
		let t9 = splat(0i32 as u32);
		sta_u32(t8, live, t9);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `replaced_one`.
#[inline(never)]
pub(super) unsafe fn i781d333226f762d9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 112]; 32];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i1bcaf7f851e93a68(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r])));
	let t3 = and_r(live, t2);
	{
		let t4 = [Z; 8];
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = [Z; 8];
		let t6 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
		let t7 = icf438ac840cbeaca(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = i4c3a52aa51d21763(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !any(&t15) { break; }
			let t18 = i754518466c51669d(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, t5, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t23);
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = i4c3a52aa51d21763(l, lid0, t20, t25);
			t15 = and_r(t15, live);
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
				let t27 = icf438ac840cbeaca(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t31);
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = i4c3a52aa51d21763(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !any(&t34) { break; }
					let t37 = i754518466c51669d(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = and_r(t34, t37);
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = and_r(t39, t38);
						if any(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = add_r(x7, x10);
								let t42 = splat64(arg0 as usize as u64);
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i536f10874a7de857(l, lid0, t38, t42, t43, x11, t44);
								ia11e265216874895(l, lid0, t38, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = add_r(x7, x10);
							let t48 = splat((-1i32) as u32);
							i8354c0011105e940(l, lid0, t38, x6, t47, t48);
						}
						let t49 = x10;
						x10 = sub_r(x10, t38);
					}
					let t50 = and_r(t34, live);
					let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t53);
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = i4c3a52aa51d21763(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = ic4531d786b6ebe07(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64(arg0 as usize as u64);
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = ibdab4743a9e6c48a(l, lid0, live, t56, t57, t58);
					let t60 = and_r(live, t59);
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = and_r(t61, t60);
						if any(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = add_r(x7, x10);
								let t64 = splat64(arg0 as usize as u64);
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i536f10874a7de857(l, lid0, t60, t64, t65, t66, t67);
								ia11e265216874895(l, lid0, t60, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = add_r(x7, x10);
							let t71 = splat((-1i32) as u32);
							i8354c0011105e940(l, lid0, t60, x6, t70, t71);
						}
						let t72 = x10;
						x10 = sub_r(x10, t60);
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = and_r(t74, live);
			if any(&t75) {
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = add_r(x7, x10);
					let t77 = splat(x16);
					let t78 = i660936b70cfa89db(l, lid0, live, x2, x3, t77);
					ia11e265216874895(l, lid0, live, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = add_r(x7, x10);
				let t81 = splat(1i32 as u32);
				i8354c0011105e940(l, lid0, live, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = add_r(x10, t82);
			res = bsl_r(live, t83, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `merge_places_inner`.
#[inline(never)]
pub(super) unsafe fn i78517571b79d7715(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifc3b415854bb4f11(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i78ad720d6cd5c0eb(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on(live, t14);
		let t35 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		x14 = i2f55bcabb67d7702(l, lid0, live, t33, t1, t35, t37);
		let t38 = i8f5c2dc3a8947b95(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			iae63bf34628b3abc(l, lid0, t40, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t41 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t45 = mul_r(t43, t44);
		let t46 = clt_r(x9, t45);
		let t47 = and_r(live, t46);
		if any(&t47) {
			let t48 = i32c6edf0058cd6df(l, lid0, t47, t10.as_ptr() as *const u8, 0u32, x12);
			i963476708b4732e0(l, lid0, t47, x12, t31.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t49 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i32c6edf0058cd6df(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = add_r(t54, t55);
		let t57 = mul_r(t51, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = i32c6edf0058cd6df(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			i93b4a04e8e57a6a3(l, lid0, t59, x12, t31.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `sw_of`.
#[inline(never)]
pub(super) unsafe fn i78ad720d6cd5c0eb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 40]; 32] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [[Z; 8]; 9];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w(x3_0, live);
	let t1 = splat(320u32);
	let t2 = i7e082e86125f443e(l, lid0, live, t1);
	let t3 = splat(4194304u32);
	x4 = add_r(t2, t3);
	let t4 = splat(64u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(1u32);
	let t7 = sub_r(t5, t6);
	x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6)));
	x3_8 = x4;
	let t8 = splat(8u32);
	let t9 = mul_r(t8, x1);
	let t10 = add_r(x4, t9);
	x4 = i7e082e86125f443e(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = add_r(x5, t6);
	let t12 = mul_r(t8, t11);
	let t13 = add_r(x4, t12);
	x4 = i7e082e86125f443e(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = i8ade7bc3d5575d9c(l, lid0, live, x1);
	let t15 = splat(16u32);
	let t16 = mul_r(t15, t14);
	let t17 = add_r(x4, t16);
	x4 = i7e082e86125f443e(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = mul_r(t8, x2);
	let t19 = add_r(x4, t18);
	x4 = i7e082e86125f443e(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat(4u32);
	let t21 = mul_r(t20, x2);
	let t22 = add_r(x4, t21);
	x4 = i7e082e86125f443e(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = mul_r(t20, x2);
	let t24 = add_r(x4, t23);
	x4 = i7e082e86125f443e(l, lid0, live, t24);
	x3_32 = x4;
	let mut t25 = [[0u8; 40]; 32];
	let t26 = words16(x3_0);
	let t27 = words8(x3_8);
	let t28 = words8(x3_12);
	let t29 = words8(x3_16);
	let t30 = words8(x3_20);
	let t31 = words8(x3_24);
	let t32 = words8(x3_28);
	let t33 = words8(x3_32);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t30[j]); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `consolidate_stats_inner`.
#[inline(never)]
pub(super) unsafe fn i78fb32aa2a6ac235(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = idf3d83862567450d(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia80f21088587b443(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ia80f21088587b443(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i7dceeecfd324d02c(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i78ad720d6cd5c0eb(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = if10ad79210918743(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t36 = i1247c69c0756d331(l, lid0, splat(u32::MAX), x17, t35);
	ie6c75640d3f0c7b3(l, lid0, x17, t34.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `sk_reg`.
#[inline(always)]
pub(super) unsafe fn i79b42e497948876f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, 56u64 as u32);
	res = lo(t0);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7ab2e84701c11358(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i17dbef0e0d90a33e(l, lid0, live, x0, x1, x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	x5 = ib25ca9fbf11f2ca0(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = ifa34b49ebd70137e(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = and_r(x3, t1);
	let t3 = mul_r(t2, x4);
	let t4 = i9c65404face42682(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = and_r(t4, x6);
	let t5 = eq64(x7, x6);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	if any(&t7) {
		let t9: [uint32x4_t; 16];
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words16(x0);
			let t12 = words16(x1);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat64((((t12[32 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as usize as u64);
				let t18 = splat(t13[j]);
				let t19 = i498a9977565b0dbe(l, lid0, splat(u32::MAX), t16, t17, x2.wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t19[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = i498a9977565b0dbe(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `rel_end`.
#[inline(always)]
pub(super) unsafe fn i7af55189104a6a9d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i37fe9192d745a96a(l, lid0, live, x0);
	let t1 = i3b47668a112dab9d(l, lid0, live, x0, 0u64);
	res = add_r(t0, t1);
	return res;
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i7b0afcd00579a0ee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
	let t2 = and_r(live, t1);
	{
		let t3 = [Z; 8];
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t5 = splat(1u32);
		let t6 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r]));
		let t11 = and_r(live, t10);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t11, t13);
			let t16 = bic_r(t11, t13);
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = [Z; 8];
				let t20 = and_r(t16, t18);
				let t21 = bic_r(t16, t18);
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = [Z; 8];
					let t26 = and_r(t21, t24);
					let t27 = bic_r(t21, t24);
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
				let t34 = and_r(t32, t33);
				t30 = and_r(t30, t34);
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t36 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32)));
				let t40 = orr_r((*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0], t39);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t41 = and_r(t30, live);
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = bic_r(live, t11);
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
			let t44 = and_r(live, t43);
			if any(&t44) {
				let t45 = i4741ef940fca6ace(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = bic_r(live, t44);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t47 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r]));
				let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r]));
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r]));
				let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r]));
				let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r]));
				let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r]));
				let t56 = t55;
				't57: {
					let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z)));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i4741ef940fca6ace(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = bic_r(live, t58);
					}
					let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1))));
					if any(&t61) {
						let t62 = i4741ef940fca6ace(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = bic_r(live, t61);
					}
					let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i4741ef940fca6ace(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = bic_r(live, t63);
					}
					let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i4741ef940fca6ace(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = bic_r(live, t66);
					}
					let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i4741ef940fca6ace(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = bic_r(live, t69);
					}
					let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5))));
					if any(&t72) {
						let t73 = i12bd7a990b51994e(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = [Z; 8];
						let t77 = and_r(t72, t75);
						let t78 = bic_r(t72, t75);
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = i4741ef940fca6ace(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = bic_r(live, t72);
					}
					let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t82 = sub_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t83 = i4741ef940fca6ace(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = bic_r(live, t80);
					}
				}
			}
		}
	}
	res
}

/// `ukl_reduce64`.
#[inline(never)]
pub(super) unsafe fn i7b7c85acc02c2f8d(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words16(t1);
		t0 = { let j = 0usize; ((t3[32 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = [Z; 16];
		let t5 = mvn_r(x3);
		{
			t4 = bsl_w(x3, x2, t4);
		}
		{
			t4 = bsl_w(t5, x1, t4);
		}
		let t6 = words16(t4);
		t0 = { let j = 0usize; ((t6[32 + j] as u64) << 32 | t6[j] as u64) };
	}
	res = splat64(t0);
	return res;
}

/// `replace_rows_replace_items_inner`.
#[inline(never)]
pub(super) unsafe fn i7bc6f5ea398c4d52(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = i064c35ef319d2115(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_first`.
#[inline(never)]
pub(super) unsafe fn i7c3eabb075c88ea4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(32u64));
	res = ieb153e3e9dbe5727(l, lid0, live, t1, t2, x1);
	return res;
}

/// `cache_sizes`.
#[inline(never)]
pub(super) unsafe fn i7d2e013aa2a0db10(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = [Z; 8];
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r]));
	let t9 = cat_w(t7, t8);
	let t10 = add64(splat64((x2.as_mut_ptr() as *const u8) as usize as u64), t9);
	let t11 = cat_w(lo(t10), hi(t10));
	res = i2b50a28420cba537(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `clif_f16_column`.
#[inline(never)]
pub(super) unsafe fn i7d55385081affc36(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = idbcfc6e26d9707bc(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = i35131172665caa1e(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = idbcfc6e26d9707bc(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32)));
	let t5 = sub_r(t3, t4);
	let t6 = splat(1024u32);
	x5 = ic66877c3eb8a5d9c(l, lid0, live, t5, t6);
	let t7 = i35131172665caa1e(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = mul_r(x5, t7);
	res = add_r(x4, t8);
	return res;
}

/// `keys_of`.
#[inline(never)]
pub(super) unsafe fn i7dceeecfd324d02c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = if10ad79210918743(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(24u64));
		let t7 = lda_u32(t6, live);
		let t8 = splat(x4);
		let t9 = clt_r(t8, t7);
		let t10 = and_r(t9, live);
		if !any(&t10) { break; }
		let t11 = ix_on(live, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(live, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		x5 = i179eb5ff46e9340c(l, lid0, live, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		loop {
			let t24 = splat(x7);
			let t25 = clt_r(t24, x5);
			let t26 = and_r(t25, x6);
			let t27 = and_r(t26, live);
			if !any(&t27) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t32);
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t37 = cat_w(t35, t36);
			let t38 = add64(t34, t37);
			let t39 = add64(t38, splat64((x7 as u64).wrapping_mul(4u64)));
			let t40 = lda_u32(t39, live);
			let t41 = splat(x7);
			x6 = ceq_r(t40, t41);
			let t42 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x3 = orr_r(x3, x6);
		let t43 = ix_on(live, t1);
		let t44 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = t44;
		let t46 = splat(1u32);
		let t47 = add_r(t44, t46);
		let t48 = words8(t1);
		stj_u32(live, t47, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 184));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t51 = cat_w(lo(t49), lo(t50));
		let t52 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t51);
		let t53 = cat_w(lo(t52), hi(t52));
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
		let t56 = cat_w(t54, t55);
		let t57 = add64(t53, t56);
		sta_u32(t57, live, x5);
		let t58 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t59 = splat(8u32);
	let t60 = cle_r(x2, t59);
	let t61 = mvn_r(x3);
	let t62 = and_r(t60, t61);
	let t63 = and_r(t62, live);
	if any(&t63) {
		x8 = 0u32;
		loop {
			let t64 = splat(x8);
			let t65 = clt_r(t64, x2);
			let t66 = and_r(t65, live);
			if !any(&t66) { break; }
			let t67 = ix_on(live, t1);
			let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
			let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t71 = cat_w(lo(t69), lo(t70));
			let t72 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t71);
			let t73 = cat_w(lo(t72), hi(t72));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t68[r]));
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t68[r]));
			let t76 = cat_w(t74, t75);
			let t77 = add64(t73, t76);
			let t78 = add64(t77, splat64((x8 as u64).wrapping_mul(4u64)));
			let t79 = splat(x8);
			sta_u32(t78, live, t79);
			let t80 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t81 = ix_on(live, t1);
		let t82 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t81, 184);
		let t83 = t82;
		let t84 = splat(1u32);
		let t85 = add_r(t82, t84);
		let t86 = words8(t1);
		stj_u32(live, t85, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 184));
		let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t89);
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t83[r]));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t83[r]));
		let t94 = cat_w(t92, t93);
		let t95 = add64(t91, t94);
		sta_u32(t95, live, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `r64`.
#[inline(always)]
pub(super) unsafe fn i7e082e86125f443e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(63u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(!63u32);
	res = and_r(t1, t2);
	return res;
}

/// `ukl_atomic_cas`.
#[inline(always)]
pub(super) unsafe fn i7e1de8f0e2e5e9bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `own_hash`.
#[inline(never)]
pub(super) unsafe fn i7e61061b95cd9d0a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = add64(x3, splat64((x6 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = ia31a4da70d521400(l, lid0, t0, x0, x1, x2, t4);
		let t6 = i35802de695efe9f3(l, lid0, t0, x0, 0u64, x5, t5);
		x5 = bsl_w(t0, t6, x5);
		let t7 = and_r(t0, live);
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `sk_remove`.
#[inline(never)]
pub(super) unsafe fn i7e761e4029fe30ec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: [uint32x4_t; 16] = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x11] = [[Z; 8]; 3];
	let [mut x3, mut x8] = [[Z; 16]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = and_r(t8, live);
	if any(&t9) {
		return;
	}
	x3 = idb267e377e4a1a09(l, lid0, live, x1);
	x4 = i79b42e497948876f(l, lid0, live, x3);
	x5 = i8e2a41469f5b260a(l, lid0, live, x3);
	let t10 = sub64(splat64(0u64), x2_w);
	ic69a0750aba2244d(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = sub64(t11, x2_w);
	sta_u64(x0, live, t12);
	let t13 = add64(x0, splat64(8u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = and_r(t16, live);
	if any(&t17) {
		i505b2ec1b7fce01a(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = add64(x0, splat64(8u64));
		let t19: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = and_r(t21, live);
		if any(&t22) {
			i1159e60f19ea159e(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = add64(x0, splat64(8u64));
			let t24: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = and_r(t26, live);
			if any(&t27) {
				let t28 = i9f176798245c8a82(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(0i64 as u64));
				let t30 = and_r(t29, live);
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					if !(x6 < 256u32) { break; }
					let t31 = add64(x0, splat64(80u64));
					let t32: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t33 = add64(t31, splat64(x6 as u64));
					let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((x6 as u64) as u64 as usize));
					let t35 = splat(0u8 as u32);
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					let t38 = add64(x0, splat64(16u64));
					let t39: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(16u64 as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(x7 as u64), t40);
					t37 = and_r(t37, t41);
					if !any(&t37) { break; }
					let mut t42 = [Z; 8];
					let t43 = add64(x0, splat64(1360u64));
					let t44: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
					let t45 = add64(t43, splat64((x7 as u64).wrapping_mul(16u64)));
					let t46: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
					let t47 = add64(t45, splat64(1u64.wrapping_mul(8u64)));
					let t48: [usize; 32] = core::array::from_fn(|j| t46[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(0i64 as u64), t49);
					let t51 = and_r(t50, t37);
					if any(&t51) {
						t42 = orr_r(t42, t37);
					}
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r]));
					if any(&t52) {
						let t53 = add64(x0, splat64(1360u64));
						let t54: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
						let t55 = add64(t53, splat64((x7 as u64).wrapping_mul(16u64)));
						let t56: [usize; 32] = core::array::from_fn(|j| t54[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
						let t57 = add64(t55, splat64(0u64.wrapping_mul(8u64)));
						let t58: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						x8 = idb267e377e4a1a09(l, lid0, t37, t59);
						x9 = i79b42e497948876f(l, lid0, t37, x8);
						x10 = i8e2a41469f5b260a(l, lid0, t37, x8);
						let t60 = add64(x0, splat64(80u64));
						let t61: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
						let t62: [uint32x4_t; 8] = lo(x9);
						let t63 = add64(t60, cat_w(t62, [Z; 8]));
						let t64 = lda_u8(t63, t37);
						let t65 = splat(x10);
						let t66 = cgt_r(t65, t64);
						let t67 = and_r(t66, t37);
						if any(&t67) {
							let t68 = add64(x0, splat64(80u64));
							let t69: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
							let t70: [uint32x4_t; 8] = lo(x9);
							let t71 = add64(t68, cat_w(t70, [Z; 8]));
							let t72 = splat((x10 as u8) as u32);
							sta_u8(t71, t37, t72);
						}
					}
					let t73 = and_r(t37, live);
					let t74 = x7;
					x7 = x7.wrapping_add(1u32);
				}
			} else {
				x11 = i2de9ff3b0177a601(l, lid0, live, x4, x5);
				let t75 = add64(x0, splat64(51536u64));
				let t76: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t79 = cat_w(t77, t78);
				let t80 = add64(t75, t79);
				let t81 = lda_u32(t80, live);
				let t82: [uint32x4_t; 8] = lo(x2_w);
				let t83 = cgt_r(t81, t82);
				let mut t84 = [Z; 8];
				let t85 = and_r(live, t83);
				let t86 = bic_r(live, t83);
				{
					let t87 = add64(x0, splat64(51536u64));
					let t88: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t91 = cat_w(t89, t90);
					let t92 = add64(t87, t91);
					let t93 = lda_u32(t92, t85);
					let t94: [uint32x4_t; 8] = lo(x2_w);
					let t95 = sub_r(t93, t94);
					t84 = bsl_r(t85, t95, t84);
				}
				{
					let t96 = [Z; 8];
					t84 = bsl_r(t86, t96, t84);
				}
				let t97 = add64(x0, splat64(51536u64));
				let t98: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t101 = cat_w(t99, t100);
				let t102 = add64(t97, t101);
				sta_u32(t102, live, t84);
				let t103: u32;
				if ((x5) < (32u32)) {
					t103 = x5;
				} else {
					t103 = 32u32;
				}
				x12 = t103;
				let t104 = add64(x0, splat64(51536u64));
				let t105: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t108 = cat_w(t106, t107);
				let t109 = add64(t104, t108);
				let t110 = lda_u32(t109, live);
				let t111 = [Z; 8];
				let t112 = ceq_r(t110, t111);
				let t113 = add64(x0, splat64(80u64));
				let t114: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
				let t115: [uint32x4_t; 8] = lo(x4);
				let t116 = add64(t113, cat_w(t115, [Z; 8]));
				let t117 = lda_u8(t116, live);
				let t118 = splat(x12);
				let t119 = cge_r(t118, t117);
				let t120 = and_r(t112, t119);
				let t121 = and_r(t120, live);
				if any(&t121) {
					let t122 = i07e78e6e6ffc0e7c(l, lid0, live, x0, x4);
					let t123 = add64(x0, splat64(80u64));
					let t124: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t125: [uint32x4_t; 8] = lo(x4);
					let t126 = add64(t123, cat_w(t125, [Z; 8]));
					let t127 = splat(t122 as u32);
					sta_u8(t126, live, t127);
				}
			}
		}
	}
}

/// `k0_pass_scan_inner`.
#[inline(never)]
pub(super) unsafe fn i7ec963b5b5ec6fbb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [[uint32x4_t; 16]; 25] = [[Z; 16]; 25];
	let mut x28 = [[0u8; 136]; 32];
	let mut x29: [[uint32x4_t; 8]; 8] = [[Z; 8]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [[Z; 8]; 12];
	let [mut x15, mut x16, mut x17, mut x20, mut x23] = [[Z; 16]; 5];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = ia80f21088587b443(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = ibc33ca054547fb87(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	x19 = i394eac75ede6698c(l, lid0, splat(u32::MAX), x15, x18);
	x20 = splat64(9223372036854775807u64);
	x21 = 0u32;
	loop {
		let t23 = splat(x21);
		let t24 = clt_r(t23, x19);
		if !any(&t24) { break; }
		x22 = x9.wrapping_add(x21);
		let t25 = iota(x22);
		let t26 = clt_r(t25, x19);
		let mut t27: [uint32x4_t; 8] = t26;
		if any(&t26) {
			let t28 = i3ca098e3b64bf091(l, lid0, t26, x18);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
			let t30 = add_r(t28, t29);
			let t31: [uint32x4_t; 8] = lo(t30);
			let t32 = add64(x15, cat_w(t31, [Z; 8]));
			let t33 = lda_u32(t32, t26);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(t33, t34);
			t27 = bsl_r(t26, t35, t27);
		}
		let mut t36 = [Z; 16];
		let t37 = mvn_r(t27);
		{
			let t38 = cat_w(lo(t25), [Z; 8]);
			t36 = bsl_w(t27, t38, t36);
		}
		{
			let t39 = splat64(9223372036854775807u64);
			t36 = bsl_w(t37, t39, t36);
		}
		x23 = t36;
		x23 = i6862ea4977790119(l, lid0, 1u32, x23, x9, x10, arg8);
		let t40 = lt64(x23, x20);
		let mut t41 = [Z; 16];
		let t42 = mvn_r(t40);
		{
			t41 = bsl_w(t40, x23, t41);
		}
		{
			t41 = bsl_w(t42, x20, t41);
		}
		x20 = t41;
		x21 = x21.wrapping_add(x10);
	}
	let t43 = ne64(x20, splat64(9223372036854775807u64));
	if any(&t43) {
		let t44 = iota(x9);
		let t45 = cne_r(t44, t0);
		let t46 = and_r(t43, t45);
		{
			live = bic_r(live, t46);
		}
		let t47 = and_r(t43, live);
		if any(&t47) {
			x26 = splat(4294967295u32);
			let t48: [uint32x4_t; 8] = lo(x20);
			x27 = i1bbf7b298dd7e82f(l, lid0, t47, arg0, arg1, arg2, t48, &mut x24, &mut x25);
			let t49 = words8(t47);
			for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t50 = words8(t47);
			for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t51 = iota(0u32);
			let t52 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 136));
			let t53 = words8(t47);
			for j in 0..32 { if t53[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t54 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t54[j] as usize * 136));
			let t55 = words8(t47);
			for j in 0..32 { if t55[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t56 = splat64(0u64);
			let t57 = words8(t51);
			stj_u64(t47, t56, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t57[j] as usize * 136));
			let t58 = splat(if 0i32 != 0 { 1 } else { 0 });
			let t59 = words8(t51);
			stj_u8(t47, t58, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t59[j] as usize * 136));
			let t60 = splat(0i32 as u32);
			let t61 = words8(t51);
			stj_u32(t47, t60, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t61[j] as usize * 136));
			let t62 = x28.as_mut_ptr() as *const u8;
			let t63 = ia8067c99828c18c9(l, lid0, t47, &mut x24, t62, 0u32, x27, &mut x26);
			let t64 = add64(x15, splat64(328u64));
			let t65: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(328u64 as u64 as usize));
			sta_u32(t64, t47, t63);
			let t66 = add64(x15, splat64(320u64));
			let t67: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(320u64 as u64 as usize));
			let t68 = cat_w(lo(x26), [Z; 8]);
			sta_u64(t66, t47, t68);
			let t69 = add64(x15, splat64(332u64));
			let t70: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(332u64 as u64 as usize));
			sta_u32(t69, t47, x25);
			let t71 = add64(x15, splat64(344u64));
			let t72: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t71, t47, x24[21]);
			live = bic_r(live, t47);
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t73 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			x29[t73] = bsl_r(live, t0, x29[t73]);
			let t74 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			let t75 = splat(x31);
			let t76 = clt_r(t75, x19);
			let t77 = and_r(t76, live);
			if !any(&t77) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t78 = iota(x32);
				let t79 = clt_r(t78, x19);
				let mut t80 = [Z; 8];
				let t81 = and_r(live, t79);
				let t82 = bic_r(live, t79);
				if any(&t81) {
					let t83 = i3ca098e3b64bf091(l, lid0, t81, x18);
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t85 = add_r(t83, t84);
					let t86: [uint32x4_t; 8] = lo(t85);
					let t87 = add64(x15, cat_w(t86, [Z; 8]));
					let t88 = lda_u32(t87, t81);
					t80 = bsl_r(t81, t88, t80);
				}
				{
					t80 = bsl_r(t82, t0, t80);
				}
				x34 = t80;
				let t89 = i43d03b3b49b87f0f(l, lid0, live, x34, x9, x10, arg8);
				let t90 = iota(0u32);
				let t91 = ix_on(live, t90);
				x35_0 = ld_u32((t89.as_ptr() as *const u8) as *const u8, t91, 8);
				let t92 = ix_on(live, t90);
				x35_4 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
				let t93 = clt_r(t78, x19);
				let t94 = and_r(live, t93);
				{
					let t95 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t96 = add_r(x29[t95], x35_0);
					let t97 = i3ca098e3b64bf091(l, lid0, t94, x18);
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t99 = add_r(t97, t98);
					let t100: [uint32x4_t; 8] = lo(t99);
					let t101 = add64(x15, cat_w(t100, [Z; 8]));
					sta_u32(t101, t94, t96);
				}
				let t102 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t103 = add_r(x29[t102], x35_4);
				x29[t102] = bsl_r(live, t103, x29[t102]);
				let t104 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t105 = iota(x9);
		let t106 = ceq_r(t105, t0);
		let t107 = and_r(live, t106);
		{
			x36 = t0;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t108 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t109 = ceq_r(x29[t108], t0);
				let mut t110 = [Z; 8];
				let t111 = and_r(t107, t109);
				let t112 = bic_r(t107, t109);
				{
					t110 = bsl_r(t111, t0, t110);
				}
				if any(&t112) {
					let t113: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					let t114 = splat64(arg0 as usize as u64);
					let t115 = splat(t113);
					let t116 = ia80f21088587b443(l, lid0, t112, t114, t115);
					let t117 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t118 = i2f8c83c9c4679abf(l, lid0, t112, t116, x29[t117]);
					t110 = bsl_r(t112, t118, t110);
				}
				x38 = t110;
				let t119 = bits(&t107);
				if t119 != 0 {
				    let j = 31 - t119.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x38)[j]);
				}
				let t120 = splat(4294967295u32);
				let t121 = ceq_r(x38, t120);
				let mut t122 = [Z; 8];
				let t123 = and_r(t107, t121);
				let t124 = bic_r(t107, t121);
				{
					t122 = bsl_r(t123, t120, t122);
				}
				{
					let t125 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t126 = add_r(x38, x29[t125]);
					t122 = bsl_r(t124, t126, t122);
				}
				let t127 = add64(x15, splat64(352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64));
				let t128: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as u64 as usize));
				sta_u32(t127, t107, t122);
				let t129 = ceq_r(x38, t120);
				let mut t130 = [Z; 8];
				let t131 = and_r(t107, t129);
				let t132 = bic_r(t107, t129);
				{
					t130 = bsl_r(t131, t0, t130);
				}
				{
					let t133 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t130 = bsl_r(t132, x29[t133], t130);
				}
				x36 = add_r(x36, t130);
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = add64(x15, splat64(336u64));
			let t136: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(336u64 as u64 as usize));
			let t137 = cat_w(lo(x36), [Z; 8]);
			sta_u64(t135, t107, t137);
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		x39 = x9;
		let mut t138 = live;
		loop {
			let t139 = iota(x39);
			let t140 = clt_r(t139, x19);
			t138 = and_r(t138, t140);
			if !any(&t138) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t141: [uint32x4_t; 8];
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142 = i3ca098e3b64bf091(l, lid0, t138, x18);
					let t143: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t144 = add_r(t142, t143);
					let t145: [uint32x4_t; 8] = lo(t144);
					let t146 = add64(x15, cat_w(t145, [Z; 8]));
					let t147 = lda_u32(t146, t138);
					let t148 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = add_r(t148, t147);
				}
				let t149 = i3ca098e3b64bf091(l, lid0, t138, x18);
				let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
				let t151 = add_r(t149, t150);
				let t152: [uint32x4_t; 8] = lo(t151);
				let t153 = add64(x15, cat_w(t152, [Z; 8]));
				sta_u32(t153, t138, t141);
				let t154 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t155 = and_r(t138, live);
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `sk_rank_put`.
#[inline(never)]
pub(super) unsafe fn i7ed8198f9c79434c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = idb267e377e4a1a09(l, lid0, live, x1);
	let t0 = add64(x0, splat64(51536u64));
	let t1 = i79b42e497948876f(l, lid0, live, x3);
	let t2 = i8e2a41469f5b260a(l, lid0, live, x3);
	let t3 = i2de9ff3b0177a601(l, lid0, live, t1, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t0, t6);
	let t8 = lda_u32(t7, live);
	let t9: [uint32x4_t; 8] = lo(x2);
	let t10 = add_r(t8, t9);
	sta_u32(t7, live, t10);
}

/// `kept_of`.
#[inline(never)]
pub(super) unsafe fn i7ef319de2b78fda5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = icf438ac840cbeaca(l, lid0, live, arg0, a0, x2, x4);
	x12 = [Z; 8];
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i6bd205b451bb5546(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !any(&t7) { break; }
		let mut t10 = [Z; 8];
		let t11 = i4f656e8abc1f489b(l, lid0, t7, arg0, x1, x13);
		let t12 = mvn_r(t11);
		let t13 = and_r(t7, t12);
		if any(&t13) {
			t10 = orr_r(t10, t13);
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r]));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = add_r(x7, x12);
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = ic97b78eb45abbf14(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(x6 as usize as u64);
					i2f74fb015bce0545(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = add_r(x7, x12);
				let t23 = splat64(x6 as usize as u64);
				i8354c0011105e940(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = and_r(t24, t26);
			let t28 = and_r(t27, t14);
			if any(&t28) {
				let t29 = add_r(x9, x12);
				i570362f56da570fd(l, lid0, t14, x8, t29, x4);
			}
			let t30 = x12;
			x12 = sub_r(x12, t14);
		}
		let t31 = and_r(t7, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t34);
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i6bd205b451bb5546(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn i7f4221e07b5e2434(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ie07bdefa585e067a(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = id19644408068d612(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

/// `consolidate_open_inner`.
#[inline(never)]
pub(super) unsafe fn i7fff9dac0e05378d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = idf3d83862567450d(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia80f21088587b443(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	if51a83b21d6472b0(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = mvn_r(t27);
	let mut t29: [uint32x4_t; 8] = t27;
	if any(&t28) {
		let t30 = i1a6450ccb336631b(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = bic_r(live, t29);
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = ia80f21088587b443(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = i7dceeecfd324d02c(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = i700a268a2eaa4296(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = mul_r(t38, t39);
		let t41 = i78ad720d6cd5c0eb(l, lid0, live, t33, t35, t40);
		i80a638fcb3c0e9c7(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 3u32, arg5);
		let t42 = i162ef67b957a5c7f(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i3c228683969ddddb(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			i08eee6d91ba9d0c3(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `clif_rel_get`.
#[inline(never)]
pub(super) unsafe fn i805c06562be73821(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [[Z; 8]; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [[Z; 16]; 17];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = [Z; 8];
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = add64(x0, splat64(x5.wrapping_add(144u64)));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r]));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = add64(x10, splat64(8u64));
				let t10 = add64(x0, t9);
				x17 = lda_u32(t10, live);
				let t11 = add64(x10, splat64(144u64));
				let t12 = add64(x0, t11);
				x13 = lda_u64(t12, live);
				let t13 = clt_r(x6, x17);
				x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t13[r]));
				let t14 = ne64(x13, splat64(0u64));
				x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
				let t15 = and_r(x18, x19);
				x20 = core::array::from_fn(|r| vandq_u32(t15[r], vdupq_n_u32(255)));
				let t16 = cne_r(x20, t4);
				let t17 = and_r(t16, live);
				if any(&t17) {
					let t18 = add64(x10, splat64(4u64));
					let t19 = add64(x0, t18);
					x21 = lda_u32(t19, live);
					let t20 = splat(64u32);
					x22 = and_r(x21, t20);
					let t21 = cne_r(x22, t0);
					let mut t22 = [Z; 16];
					let t23 = and_r(live, t21);
					let t24 = bic_r(live, t21);
					{
						let t25 = splat64(x8);
						t22 = bsl_w(t23, t25, t22);
					}
					{
						t22 = bsl_w(t24, x10, t22);
					}
					x23 = t22;
					x24 = add64(x23, x13);
					let t26 = add64(x10, splat64(152u64));
					let t27 = add64(x0, t26);
					x25 = lda_u64(t27, live);
					let t28 = add64(x10, splat64(160u64));
					let t29 = add64(x0, t28);
					x26 = lda_u32(t29, live);
					let t30 = ne64(x25, splat64(0u64));
					x27 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
					let t31 = clt_r(x6, x26);
					x28 = core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r]));
					let t32 = and_r(x27, x28);
					x29 = core::array::from_fn(|r| vandq_u32(t32[r], vdupq_n_u32(255)));
					x30 = add64(x10, x25);
					let t33 = cne_r(x29, t4);
					let mut t34 = [Z; 16];
					let t35 = and_r(live, t33);
					let t36 = bic_r(live, t33);
					{
						t34 = bsl_w(t35, x30, t34);
					}
					{
						t34 = bsl_w(t36, x24, t34);
					}
					x31 = t34;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = sub_r(x6, x12);
		x36 = add64(x11, splat64(40u64));
		x37 = ia19e20c323b2d5a8(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t37 = add64(x0, splat64(x5.wrapping_add(8u64)));
		x39 = lda_u32(t37, live);
		x40 = sub_r(x6, x39);
		x41 = x5.wrapping_add(40u64);
		let t38 = splat64(x41);
		x42 = ia19e20c323b2d5a8(l, lid0, live, x0, t38, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `phase_open`.
#[inline(never)]
pub(super) unsafe fn i80a638fcb3c0e9c7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [[uint32x4_t; 8]; 16] = [[Z; 8]; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [[Z; 8]; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = if10ad79210918743(l, lid0, live, x0b, x0i);
	x7 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
	x8 = i700a268a2eaa4296(l, lid0, live, x1b, x1i);
	x9 = sub_r(x7, x8);
	x11 = 0u32;
	loop {
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(32u32.wrapping_add(x11) as u64));
		let t7 = lda_u8(t6, live);
		let t8 = splat(1u32);
		let t9 = ceq_r(t7, t8);
		let mut t10 = [Z; 8];
		let t11 = and_r(live, t9);
		let t12 = bic_r(live, t9);
		{
			let t13 = splat(8u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14 = splat(65540u32);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t18 = splat(65540u32);
	let t19 = iota(0u32);
	let t20 = words8(t19);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 24));
	let t21 = splat(8u32);
	let t22 = words8(t19);
	stj_u32(live, t21, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t22[j] as usize * 24));
	let t23 = splat(4u32);
	let t24 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t24[j] as usize * 24));
	let t25 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t25[j] as usize * 24));
	let t26 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 24));
	let t27 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t27[j] as usize * 24));
	let t28 = words8(live);
	for j in 0..32 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words8(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words8(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t32, 40);
	let t34 = add64(t33, splat64(48u64));
	let t35 = lda_u8(t34, live);
	x14 = i48a4a5a69390d718(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = splat(6u32);
	let t37 = [Z; 8];
	x15 = i3b9ea482a65c06a6(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 0u32, t36, t37, x7);
	let t38 = splat(2u32);
	x16 = i9992f637c7d8a425(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 0u32, t38, t37, x9);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x14, t39);
	let t41 = ceq_r(x15, t39);
	let t42 = orr_r(t40, t41);
	let t43 = ceq_r(x16, t39);
	let t44 = orr_r(t42, t43);
	let t45 = and_r(live, t44);
	{
		live = bic_r(live, t45);
	}
	if any(&live) {
		let t46 = ix_on(live, t31);
		let t47 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t46, 40);
		let t48 = cne_r(t47, t39);
		let t49 = and_r(t48, live);
		if any(&t49) {
			let t50 = ix_on(live, t31);
			let t51 = ld_u64(x0b as *const u8, t50, 40);
			let t52 = ix_on(live, t31);
			let t53 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t52, 40);
			let t54 = i82077382454d6ac7(l, lid0, live, t51, t53);
			let t55 = ix_on(live, t19);
			x17_36 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(36) as *const u8, t55, 64);
			let t56 = ix_on(live, t31);
			let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
			let t58 = ix_on(live, t31);
			let t59 = ld_u64(x0b as *const u8, t58, 40);
			let t60 = ix_on(live, t31);
			let t61 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t60, 40);
			let t62 = ia80f21088587b443(l, lid0, live, t59, t61);
			let t63 = add64(t62, splat64(336u64));
			let t64 = lda_u64(t63, live);
			let t65: [uint32x4_t; 8] = lo(t64);
			i68d3929c0d4545d6(l, lid0, live, x2, x14, t57, t65, x17_36);
		}
		let t66 = i7dceeecfd324d02c(l, lid0, live, x0b, x0i);
		let t67 = ix_on(live, t19);
		let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = i53078049ddd9c6ae(l, lid0, live, x2, arg5, 1u32, x14, t68, 1i32 != 0);
		let t70 = mvn_r(t69);
		let t71 = bic_r(live, t70);
		let mut t72: [uint32x4_t; 8] = t70;
		if any(&t71) {
			let t73 = i53078049ddd9c6ae(l, lid0, t71, x2, arg5, 1u32, x15, t37, 0i32 != 0);
			let t74 = mvn_r(t73);
			t72 = bsl_r(t71, t74, t72);
		}
		let t75 = bic_r(live, t72);
		let mut t76: [uint32x4_t; 8] = t72;
		if any(&t75) {
			let t77 = i53078049ddd9c6ae(l, lid0, t75, x2, arg5, 1u32, x16, t37, 0i32 != 0);
			let t78 = mvn_r(t77);
			t76 = bsl_r(t75, t78, t76);
		}
		let t79 = and_r(live, t76);
		{
			live = bic_r(live, t79);
		}
		if any(&live) {
			let t80 = iee351d72c0be3306(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t81 = mvn_r(t80);
			let t82 = bic_r(live, t81);
			let mut t83: [uint32x4_t; 8] = t81;
			if any(&t82) {
				let t84 = iee351d72c0be3306(l, lid0, t82, x2, arg5, 1u32, x16, x9);
				let t85 = mvn_r(t84);
				t83 = bsl_r(t82, t85, t83);
			}
			let t86 = and_r(live, t83);
			{
				live = bic_r(live, t86);
			}
			if any(&live) {
				let t87 = add64(x2, splat64(320u64));
				let t88 = splat64(232u64);
				sta_u64(t87, live, t88);
				let t89 = add64(x2, splat64(328u64));
				let t90 = splat(811155788u32);
				sta_u32(t89, live, t90);
				let t91 = add64(x2, splat64(332u64));
				let t92 = splat(1u32);
				sta_u32(t91, live, t92);
				let t93 = add64(x2, splat64(336u64));
				let t94 = cat_w(lo(x14), [Z; 8]);
				sta_u64(t93, live, t94);
				let t95 = add64(x2, splat64(344u64));
				let t96 = cat_w(lo(x15), [Z; 8]);
				sta_u64(t95, live, t96);
				let t97 = add64(x2, splat64(352u64));
				let t98 = cat_w(lo(x16), [Z; 8]);
				sta_u64(t97, live, t98);
				x18 = 360u32;
				loop {
					if !(x18 < 424u32) { break; }
					let t99 = add64(x2, splat64(x18 as u64));
					sta_u32(t99, live, t37);
					x18 = x18.wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					if !(x19 < 128u32) { break; }
					let t100 = ix_on(live, t31);
					let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
					let t102 = add64(t101, splat64(x19 as u64));
					let t103 = lda_u32(t102, live);
					let t104 = add64(x2, splat64(424u32.wrapping_add(x19) as u64));
					sta_u32(t104, live, t103);
					x19 = x19.wrapping_add(4u32);
				}
				let t105 = iota(x3i);
				let t106 = ix_on(live, t105);
				let t107 = ld_u32(x3b.wrapping_add(32u64 as usize) as *const u8, t106, 40);
				let t108 = cat_w(lo(t107), [Z; 8]);
				let t109 = i76669831f2634dac(l, lid0, live, arg5, x4, t108);
			}
		}
	}
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i810d6c5a38c637a5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32))));
	x4 = ibb728becfb27f1e9(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = if687300bef19b4a1(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
			let t10 = i7d55385081affc36(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = ifec17e16d6a74b54(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = and_r(t17, splat64(!255u64));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(t8, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !any(&t39) { break; }
				let t41 = i34488f804126bff2(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn i8178b2aa54d490f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x10 = [Z; 8];
	let [mut x7, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i2648716bf62ebfa2(l, lid0, live, x0, 0u32);
	let t0 = i2648716bf62ebfa2(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i2648716bf62ebfa2(l, lid0, live, x0, 48u32);
	x6 = i5fe9df12155a3582(l, lid0, live, x0, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, splat64(x5));
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !any(&t1) { break; }
		let t3 = mul64(splat64(8u64), x8);
		let t4 = add64(splat64(x6), t3);
		let t5 = cat_w(t1, t1);
		let t6 = and_r(t4, t5);
		let t7 = add64(splat64(a0 as usize as u64), t6);
		x9 = lda_u64(t7, t1);
		let t8 = eq64(x9, splat64(0u64));
		let t9 = and_r(t1, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t1, live);
		if any(&t11) {
			let t12: [uint32x4_t; 8] = lo(x9);
			let t13 = splat(1u32);
			x10 = sub_r(t12, t13);
			let t14 = and_r(x9, splat64(18446744069414584320u64));
			let t15 = eq64(t14, x7);
			let t16: [uint32x4_t; 8] = lo(x10);
			let t17 = ge64(cat_w(t16, [Z; 8]), splat64(x3));
			let t18 = and_r(t15, t17);
			let t19: [uint32x4_t; 8] = lo(x10);
			let t20 = lt64(cat_w(t19, [Z; 8]), splat64(x4));
			let t21 = and_r(t18, t20);
			let t22 = and_r(t11, t21);
			let mut t23: [uint32x4_t; 8] = t21;
			if any(&t22) {
				let t24: [uint32x4_t; 8] = lo(x10);
				let t25 = sub64(cat_w(t24, [Z; 8]), splat64(x3));
				let t26 = i26ad30f2fc755acd(l, lid0, t22, x0, t25, x1);
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = and_r(t11, t23);
			{
				res = bsl_r(t27, x10, res);
				live = bic_r(live, t27);
			}
		}
		let t28 = and_r(t1, live);
		let t29 = add64(x8, splat64(1u64));
		x8 = and_r(t29, splat64(x5));
		t1 = and_r(t1, live);
	}
	res
}

/// `layer_of`.
#[inline(never)]
pub(super) unsafe fn i82077382454d6ac7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [[Z; 8]; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [[Z; 16]; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = ia80f21088587b443(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = add64(x2, splat64(336u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = add64(x2, t3);
	let t4 = addrs_w(x3_0, live);
	let t5 = add64(x2, splat64(344u64));
	let t6: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = add64(x2, t7);
	let t8 = addrs_w(x3_8, live);
	let t9 = add64(x2, splat64(352u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = add64(x2, t11);
	let t12 = addrs_w(x3_16, live);
	x3_32 = i37fe9192d745a96a(l, lid0, live, x3_0);
	x3_36 = i7af55189104a6a9d(l, lid0, live, x3_0);
	let t13 = add64(x3_0, splat64(4u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = and_r(t15, t16);
	let t18 = [Z; 8];
	let t19 = cne_r(t17, t18);
	let mut t20 = [Z; 8];
	let t21 = and_r(live, t19);
	let t22 = bic_r(live, t19);
	{
		let t23 = add64(x3_0, splat64(208u64));
		let t24: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = add64(x2, splat64(424u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = add64(x2, splat64(428u64));
	let t30: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = add64(x2, splat64(424u64));
	let t32: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = add64(t31, splat64(48u64));
	let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = id59723d92004553a(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 32];
	let t38 = words16(x3_0);
	let t39 = words16(x3_8);
	let t40 = words16(x3_16);
	let t41 = words16(x3_24);
	let t42 = words8(x3_32);
	let t43 = words8(x3_36);
	let t44 = words8(x3_40);
	let t45 = words8(x3_44);
	let t46 = words8(x3_48);
	let t47 = words16(x3_56);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[32 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `phase_segments`.
#[inline(never)]
pub(super) unsafe fn i824ef4def977630c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = i2f55bcabb67d7702(l, lid0, live, t2, t7, t4, t6);
	let t8 = [Z; 8];
	let t9 = cgt_r(x2, t8);
	let t10 = and_r(live, t9);
	let mut t11: [uint32x4_t; 8] = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14 = splat(1u32);
		let t15 = sub_r(x2, t14);
		let t16 = splat(4u32);
		let t17 = mul_r(t16, t15);
		let t18 = add_r(x3, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(t13, cat_w(t19, [Z; 8]));
		let t21 = lda_u32(t20, t10);
		let t22 = ix_on(t10, t0);
		let t23 = ld_u64(x1b as *const u8, t22, 64);
		let t24 = mul_r(t16, x2);
		let t25 = add_r(x3, t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27 = add64(t23, cat_w(t26, [Z; 8]));
		let t28 = lda_u32(t27, t10);
		let t29 = i1504a5cad5e3d134(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(0i32 as u32);
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = and_r(live, t11);
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = mul_r(t37, x2);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = add64(t34, cat_w(t40, [Z; 8]));
		let t42 = splat(0i32 as u32);
		sta_u32(t41, t32, t42);
		live = bic_r(live, t32);
	}
	if any(&live) {
		let t43 = splat(0i32 as u32);
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t46, 40);
			let t48 = clt_r(x5, t47);
			let t49 = and_r(t44, t48);
			let mut t50: [uint32x4_t; 8] = t48;
			if any(&t49) {
				let t51 = ceq_r(x5, x2);
				let t52 = bic_r(t49, t51);
				let mut t53: [uint32x4_t; 8] = t51;
				if any(&t52) {
					let t54 = ix_on(t52, t0);
					let t55 = ld_u64(x1b as *const u8, t54, 64);
					let t56 = splat(4u32);
					let t57 = mul_r(t56, x5);
					let t58 = add_r(x3, t57);
					let t59: [uint32x4_t; 8] = lo(t58);
					let t60 = add64(t55, cat_w(t59, [Z; 8]));
					let t61 = lda_u32(t60, t52);
					let t62 = ix_on(t52, t0);
					let t63 = ld_u64(x1b as *const u8, t62, 64);
					let t64 = mul_r(t56, x2);
					let t65 = add_r(x3, t64);
					let t66: [uint32x4_t; 8] = lo(t65);
					let t67 = add64(t63, cat_w(t66, [Z; 8]));
					let t68 = lda_u32(t67, t52);
					let t69 = i1504a5cad5e3d134(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = and_r(t44, t50);
			if !any(&t44) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = mul_r(t73, x5);
			let t75 = add_r(x3, t74);
			let t76: [uint32x4_t; 8] = lo(t75);
			let t77 = add64(t72, cat_w(t76, [Z; 8]));
			let t78 = lda_u32(t77, t44);
			let t79 = ib4181d556e18a994(l, lid0, t44, x0b, x0i, t78);
			let t80 = add_r(x4, t79);
			x4 = bsl_r(t44, t80, x4);
			let t81 = and_r(t44, live);
			let t82 = splat(1u32);
			let t83 = add_r(x5, t82);
			let t84 = x5;
			x5 = t83;
		}
		let t85 = splat((-1i32) as u32);
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t85[r])));
		let t87 = splat(1i32 as u32);
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
		let t89 = orr_r(t86, t88);
		let t90 = and_r(live, t89);
		if any(&t90) {
			i9c637eb5dd040d11(l, lid0, t90, x1b, x1i, 1u32);
		}
		let t91 = splat((-1i32) as u32);
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r])));
		let mut t93 = [Z; 8];
		let t94 = and_r(live, t92);
		let t95 = bic_r(live, t92);
		{
			let t96 = splat((-1i32) as u32);
			t93 = bsl_r(t94, t96, t93);
		}
		{
			let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
			let mut t98 = [Z; 8];
			let t99 = and_r(t95, t97);
			let t100 = bic_r(t95, t97);
			{
				t98 = bsl_r(t99, t87, t98);
			}
			{
				t98 = bsl_r(t100, x4, t98);
			}
			t93 = bsl_r(t95, t98, t93);
		}
		let t101 = ix_on(live, t0);
		let t102 = ld_u64(x1b as *const u8, t101, 64);
		let t103 = ix_on(live, t0);
		let t104 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t103, 64);
		let t105 = splat(4u32);
		let t106 = mul_r(t105, x2);
		let t107 = add_r(t104, t106);
		let t108: [uint32x4_t; 8] = lo(t107);
		let t109 = add64(t102, cat_w(t108, [Z; 8]));
		sta_u32(t109, live, t93);
	}
}

/// `sk_bucket`.
#[inline(always)]
pub(super) unsafe fn i82a37bd77c093a20(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = and_r(lo(t0), t1);
	return res;
}

/// `merge_sketch_items_inner`.
#[inline(never)]
pub(super) unsafe fn i832456c98cb50036(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i73fbc67d3bdc32dc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `runs_diff`.
#[inline(never)]
pub(super) unsafe fn i8354c0011105e940(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	sta_u32(t6, live, x2);
}

/// `square_map_items_inner`.
#[inline(never)]
pub(super) unsafe fn i8384be25e916f02a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i08b26d960f169550(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn i83bce9f790e9eea8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = idf6a1afc47b8bfd1(l, lid0, live, x0b, x0i, 0u32);
	let t0 = idf6a1afc47b8bfd1(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = idf6a1afc47b8bfd1(l, lid0, live, x0b, x0i, 48u32);
	x6 = i394f468b676d9b28(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, x5);
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = mul64(splat64(8u64), x8);
		let t7 = add64(x6, t6);
		let t8 = add64(t5, t7);
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = and_r(t1, t9);
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t1, live);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = lo(x9);
			let t14 = splat(1u32);
			x10 = sub_r(t13, t14);
			let t15 = and_r(x9, splat64(18446744069414584320u64));
			let t16 = eq64(t15, x7);
			let t17: [uint32x4_t; 8] = lo(x10);
			let t18 = ge64(cat_w(t17, [Z; 8]), x3);
			let t19 = and_r(t16, t18);
			let t20: [uint32x4_t; 8] = lo(x10);
			let t21 = lt64(cat_w(t20, [Z; 8]), x4);
			let t22 = and_r(t19, t21);
			let t23 = and_r(t12, t22);
			let mut t24: [uint32x4_t; 8] = t22;
			if any(&t23) {
				let t25: [uint32x4_t; 8] = lo(x10);
				let t26 = sub64(cat_w(t25, [Z; 8]), x3);
				let t27 = icce043519016651f(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = and_r(t12, t24);
			{
				res = bsl_r(t28, x10, res);
				live = bic_r(live, t28);
			}
		}
		let t29 = and_r(t1, live);
		let t30 = add64(x8, splat64(1u64));
		x8 = and_r(t30, x5);
		t1 = and_r(t1, live);
	}
	res
}

