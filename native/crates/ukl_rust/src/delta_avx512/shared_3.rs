//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_pv_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b67c01057cb769c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = x3;
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 128);
	let t3 = splat(2u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t7, 128);
		let t9: R<1>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
			let mut t13 = [0u32; 16];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 20u32);
				t13[j] = t15;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t9 = ie9dee7158312ecf0(l, lid0, t5, x1, t8, 20u32);
		}
		let t16 = Z1;
		let t17: R<1> = R([vcneq_u32(t9[0], t16[0])]);
		t6 = R([vbslq_u32(t5[0], t17[0], t6[0])]);
	}
	let t18: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t18) {
		let t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x3[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t18[0], live[0])]);
		if any(&t23) {
			let t24 = splat(1u32);
			let t25: R<1> = R([vsubq_u32(x3[0], t24[0])]);
			x4 = R([vbslq_u32(t23[0], t25[0], x4[0])]);
		}
	}
	if any(&live) {
		let t26 = ix_on(live, t0);
		let t27 = ld_u64(x2b as *const u8, t26, 128);
		let t28 = ix_on(live, t0);
		let t29 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t28, 128);
		let t30 = splat64(0i64 as u64);
		x5 = i8f0a5f94d9f4c15f(l, lid0, live, x0, t27, t29, 1i32 != 0, t30, t30);
		let mut t31 = live;
		loop {
			let t32 = splat(4294967295u32);
			let t33: R<1> = R([vcneq_u32(x5[0], t32[0])]);
			t31 = R([vandq_u32(t31[0], t33[0])]);
			if !any(&t31) { break; }
			let mut t34 = Z1;
			let t35 = ix_on(t31, t0);
			let t36 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t35, 128);
			let t37 = ix_on(t31, t0);
			let t38 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t37, 128);
			let t39 = i87ac25564733b8e0(l, lid0, t31, x0, x1, t36, t38, x5);
			let t40: R<1> = R([vmvnq_u32(t39[0])]);
			let t41: R<1> = R([vandq_u32(t31[0], t40[0])]);
			if any(&t41) {
				t34 = R([vorrq_u32(t34[0], t41[0])]);
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t34[0])]);
			if any(&t42) {
				let t43 = Z1;
				let t44: R<1> = R([vceqq_u32(x4[0], t43[0])]);
				let t45: R<1> = R([vandq_u32(t42[0], t44[0])]);
				{
					res = R([vbslq_u32(t45[0], x5[0], res[0])]);
					live = R([vbicq_u32(live[0], t45[0])]);
				}
				let t46: R<1> = R([vbicq_u32(vandq_u32(t42[0], live[0]), t34[0])]);
				if any(&t46) {
					let t47 = x4;
					x4 = R([vaddq_u32(x4[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t31[0], live[0])]);
			if any(&t48) {
				let t49 = ix_on(t48, t0);
				let t50 = ld_u64(x2b as *const u8, t49, 128);
				let t51 = ix_on(t48, t0);
				let t52 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t51, 128);
				let t53 = i7d19448374910ed6(l, lid0, t48, x0, x5);
				let t54 = i4482cd6f36c0d1a2(l, lid0, t48, x0, x5);
				let t55 = i8f0a5f94d9f4c15f(l, lid0, t48, x0, t50, t52, 0i32 != 0, t53, t54);
				x5 = R([vbslq_u32(t48[0], t55[0], x5[0])]);
			}
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			let t56 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t56[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `phase_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b6ea5396992ff1d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	x3 = lda_u32(t8, live);
	let t9 = iota(x0i);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t10, 48);
	x4 = ic32e75984ffe836d(l, lid0, live, x0b, x0i, t11, x3);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x1b as *const u8, t12, 64);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t14, 64);
	let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t13 + cat_w(t18, Z1);
	let t20 = lda_u32(t19, live);
	let t21 = splat(1u32);
	x5 = R([vcneq_u32(t20[0], t21[0])]);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
	let t24: R<1> = R([vandq_u32(x5[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		ie9ed0d0cd7f4ebe6(l, lid0, t25, x1b, x1i, 2u32);
	}
	let t26: R<1> = R([vmvnq_u32(x5[0])]);
	let t27: R<1> = R([vcneq_u32(x4[0], t22[0])]);
	let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	if any(&t29) {
		ie9ed0d0cd7f4ebe6(l, lid0, t29, x1b, x1i, 3u32);
	}
	let t30: R<1> = R([vmvnq_u32(x5[0])]);
	let t31 = ix_on(live, t9);
	let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 48);
	let t33 = ne64(t32, splat64(0u64));
	let t34: R<1> = R([vandq_u32(t30[0], t33[0])]);
	let t35 = ix_on(live, t9);
	let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 48);
	let t37 = t36 + splat64(8u64);
	let t38 = lda_u32(t37, live);
	let t39 = Z1;
	let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
	let t41: R<1> = R([vandq_u32(t34[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	let mut t43: R<1> = t41;
	if any(&t42) {
		let t44 = i506320e317c43c1b(l, lid0, t42, x0b, x0i, x1b, x1i, x2);
		let t45: R<1> = R([vmvnq_u32(t44[0])]);
		t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
	}
	let t46: R<1> = R([vandq_u32(live[0], t43[0])]);
	if any(&t46) {
		ie9ed0d0cd7f4ebe6(l, lid0, t46, x1b, x1i, 4u32);
	}
	let mut t47 = Z1;
	let t48: R<1> = R([vandq_u32(live[0], x5[0])]);
	let t49: R<1> = R([vbicq_u32(live[0], x5[0])]);
	{
		t47 = R([vbslq_u32(t48[0], x4[0], t47[0])]);
	}
	{
		t47 = R([vbslq_u32(t49[0], t22[0], t47[0])]);
	}
	let t50 = ix_on(live, t0);
	let t51 = ld_u64(x1b as *const u8, t50, 64);
	let t52 = ix_on(live, t0);
	let t53 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 64);
	let t54: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t51 + cat_w(t56, Z1);
	sta_u32(t57, live, t47);
}

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b93bd43c346be7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `intern_made_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bc6fa724088a452(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icedb5d148d2073fa(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icedb5d148d2073fa(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd1cdfa0cb3bdb2(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 328u32.wrapping_add(4u32.wrapping_mul(x0));
	return res;
}

/// `tr_pop`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd5379b4be2d611(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < 32u32) { break; }
		x1 = x1.wrapping_add(x0.wrapping_shr(x2 as u32) & 1u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `cache_commit_commit_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bf04a09d1368e62(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `i128_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c3af27f6c67a55e(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wv_group_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c41a96dff000c77(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: *const u8, x5: u32, x6: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x6);
	let t2 = splat(2u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = splat64(x4 as usize as u64);
			let t12 = iota(x5);
			let t13 = Z1;
			t6 = i5eb6b67aede8ef98(l, lid0, t4, t11, t12, t13);
		}
		let t14 = ix_on(t4, t6);
		let t15 = ld_u32(x4 as *const u8, t14, 1);
		let t16: R<1>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t16 = icd90e39e546fe129(l, lid0, t4, x1, t15);
		}
		let t22 = Z1;
		let t23: R<1> = R([vceqq_u32(t16[0], t22[0])]);
		t5 = R([vbslq_u32(t4[0], t23[0], t5[0])]);
	}
	let t24: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t25 = Z1;
		res = R([vbslq_u32(t24[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], t24[0])]);
	}
	if any(&live) {
		let t26 = Z1;
		x7 = t26;
		x8 = t26;
		let t27 = iota(x5);
		let t28 = ia5cf6af0419e359e(l, lid0, live, arg0, x1, x2, x4, t27, x3);
		let t29 = t28.as_ptr() as *const u8;
		x9 = if1ca1146298320ce(l, lid0, live, t29, 0u32, x6, &mut x7, &mut x8);
		let t30 = splat(4294967295u32);
		let t31: R<1> = R([vcneq_u32(x9[0], t30[0])]);
		let mut t32 = Z1;
		let t33: R<1> = R([vandq_u32(live[0], t31[0])]);
		let t34: R<1> = R([vbicq_u32(live[0], t31[0])]);
		{
			t32 = R([vbslq_u32(t33[0], x7[0], t32[0])]);
		}
		{
			t32 = R([vbslq_u32(t34[0], t26[0], t32[0])]);
		}
		let t35: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		res = R([vbslq_u32(live[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c8f0abfc36d3c6c(l: &Launch, lid0: u32, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<2>;
	if ((x0) == (1u32)) {
		let mut t1 = Z2;
		let t2: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x1[r], t1[r])));
		}
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(t2[0], x2[r], t1[r])));
		}
		t0 = t1;
	} else {
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x2[r], t3[r])));
		}
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], x1[r], t3[r])));
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cb6125acced8fae(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = if3c5ddb872824d98(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = i83d6d3def9a4bc1c(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `ch_loc`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ccbb6aa19eaf48c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x1[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1: R<1> = R([vorrq_u32(x0[0], t0[0])]);
	let t2 = splat(x2.wrapping_shl(16u32 as u32));
	res = R([vorrq_u32(t1[0], t2[0])]);
	return res;
}

/// `ch_aggregates_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ce891783bfc6294(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x21] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x3);
	x5 = 2560u32.wrapping_add(24u32.wrapping_mul(x3));
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	x7 = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x9 = ia2ac6e933179a41c(l, lid0, live, x0, x3, &mut x8);
	let t0 = id0488f6b40ae2585(l, lid0, live, x0, x9, x8);
	x10 = splat(x7.wrapping_sub(t0));
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3: R<1> = R([vcltq_u32(t2[0], x8[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		x12 = x9.wrapping_add(168u32.wrapping_mul(x11));
		let t4: R<1>;
		let t5 = bits(&t1);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, x12, 32u32);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = i364c5a67ee7f8991(l, lid0, t1, x0, x12, 32u32);
			t4 = splat(t9);
		}
		x13 = t4;
		let t10: R<1>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, x12, 36u32);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = i364c5a67ee7f8991(l, lid0, t1, x0, x12, 36u32);
			t10 = splat(t15);
		}
		x14 = t10;
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x13[0], t16[0])]);
		let mut t18 = Z1;
		let t19: R<1> = R([vandq_u32(t1[0], t17[0])]);
		let t20: R<1> = R([vbicq_u32(t1[0], t17[0])]);
		{
			t18 = R([vbslq_u32(t19[0], t16[0], t18[0])]);
		}
		{
			let t21 = splat(1u32);
			t18 = R([vbslq_u32(t20[0], t21[0], t18[0])]);
		}
		x15 = t18;
		let mut t22 = t1;
		loop {
			let t23 = splat(2u32);
			let t24: R<1> = R([vcltq_u32(x15[0], t23[0])]);
			t22 = R([vandq_u32(t22[0], t24[0])]);
			if !any(&t22) { break; }
			let t25 = splat(x6);
			let t26: R<1> = R([vaddq_u32(t25[0], x10[0])]);
			let t27: R<1> = R([vmulq_u32(x15[0], x13[0])]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29 = splat(4u32);
			let t30: R<1> = R([vmulq_u32(t29[0], t28[0])]);
			let t31 = splat(x2);
			let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
			let t33 = ix_on(t22, t32);
			x16 = ld_u32(x0 as *const u8, t33, 1);
			let t34 = splat(48u32);
			x17 = R([vaddq_u32(x16[0], t34[0])]);
			x18 = 0u32;
			let t35 = splat(24u32);
			let t36: R<1> = R([vaddq_u32(x16[0], t35[0])]);
			let t37 = ix_on(t22, t36);
			x19 = ld_u32(x0 as *const u8, t37, 1);
			let mut t38 = t22;
			loop {
				let t39 = splat(x18);
				let t40: R<1> = R([vcltq_u32(t39[0], x19[0])]);
				t38 = R([vandq_u32(t38[0], t40[0])]);
				if !any(&t38) { break; }
				let t41: R<1> = R([vaddq_u32(x17[0], t29[0])]);
				let t42 = ix_on(t38, t41);
				x20 = ld_u32(x0 as *const u8, t42, 1);
				let t43 = splat(12u32);
				let t44: R<1> = R([vaddq_u32(x17[0], t43[0])]);
				let t45 = ix_on(t38, t44);
				x21 = ld_u32(x0 as *const u8, t45, 1);
				let t46 = splat(255u32);
				let t47: R<1> = R([vandq_u32(x21[0], t46[0])]);
				let t48: R<1> = R([vceqq_u32(t47[0], t46[0])]);
				let t49 = splat(2147483648u32);
				let t50: R<1> = R([vandq_u32(x20[0], t49[0])]);
				let t51: R<1> = R([vceqq_u32(t50[0], t16[0])]);
				let t52: R<1> = R([vandq_u32(t48[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(t38[0], t52[0])]);
				let mut t54: R<1> = t52;
				if any(&t53) {
					let t55 = splat(x4);
					let t56: R<1> = R([vceqq_u32(x20[0], t55[0])]);
					let t57: R<1> = R([vbicq_u32(t53[0], t56[0])]);
					let mut t58: R<1> = t56;
					if any(&t57) {
						let t59: R<1>;
						let t60 = bits(&t57);
						if t60.count_ones() <= 2 {
							let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
							let mut t62 = [0u32; 16];
							let mut t63 = t60;
							while t63 != 0 {
								let j = t63.trailing_zeros() as usize;
								t63 &= t63 - 1;
								let t64 = i0b4865b4d7224eed(l, lid0, splat(u32::MAX), x0, x1, x2, t61[j], x4);
								t62[j] = if t64 { u32::MAX } else { 0 };
							}
							t59 = core::mem::transmute::<[u32; 16], R<1>>(t62);
						} else {
							let t65 = i2bad18fa176f8ab6(l, lid0, t57, x0, x1, x2, x20, x4);
							t59 = splat(if t65 { u32::MAX } else { 0 });
						}
						t58 = R([vbslq_u32(t57[0], t59[0], t58[0])]);
					}
					t54 = R([vbslq_u32(t53[0], t58[0], t54[0])]);
				}
				let t66: R<1> = R([vandq_u32(t54[0], t38[0])]);
				if any(&t66) {
					let t67 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t38[0], t67[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t68: R<1> = R([vandq_u32(t38[0], live[0])]);
				if any(&t68) {
					let t69 = splat(8u32);
					let t70: R<1> = R([vaddq_u32(x17[0], t69[0])]);
					let t71 = ix_on(t38, t70);
					let t72 = ld_u32(x0 as *const u8, t71, 1);
					let t73: R<1> = R([vmulq_u32(t29[0], t72[0])]);
					let t74: R<1> = R([vaddq_u32(t69[0], t73[0])]);
					let t75: R<1> = R([vmulq_u32(t29[0], t74[0])]);
					let t76: R<1> = R([vaddq_u32(x17[0], t75[0])]);
					x17 = R([vbslq_u32(t38[0], t76[0], x17[0])]);
				}
				let t77: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t78 = x18;
				x18 = x18.wrapping_add(1u32);
				t38 = R([vandq_u32(t38[0], live[0])]);
			}
			let t79: R<1> = R([vandq_u32(t22[0], live[0])]);
			let t80 = x15;
			x15 = R([vsubq_u32(x15[0], t79[0])]);
			t22 = R([vandq_u32(t22[0], live[0])]);
		}
		let t81: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t81) {
			let t82: R<1> = R([vaddq_u32(x13[0], x14[0])]);
			x10 = R([vaddq_u32(x10[0], t82[0])]);
		}
		let t83: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t84 = x11;
		x11 = x11.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t85 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t85[0], res[0])]);
		return res;
	}
	res
}

/// `wv_end_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cf444cf789616af(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = if14f6669d904bb9c(l, lid0, live, x0, x5);
	let t2: R<1>;
	if ((t1) == (0u32)) {
		t2 = splat(4294967295u32);
	} else {
		let t3 = i6c26bb9a131a7cc4(l, lid0, live, x0, x5, x4);
		let t4 = i45f0b33370fd0a0b(l, lid0, live, x0, t3);
		t2 = ia84cdeba6a5c086c(l, lid0, live, x1, t4);
	}
	res = t2;
	return res;
}

/// `merge_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cf70511a8f6ec64(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i25387e31e9d877d6(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i69f60da5feb217b2(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 0i32 != 0;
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
		i0695b21d57337786(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, 0u64 as u64 as usize as *const u8);
		let t16 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t16) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t17 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if t17 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d4dfeed01ab2bda(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = Z1;
	x7 = t3;
	let t4 = splat(2u32);
	let t5: R<1> = R([vceqq_u32(x5[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9 = i481e1d1861dc2c3e(l, lid0, t7, x0b, x0i, x2, &mut x6, &mut x7);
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
		let t14 = i98300bafd5a76441(l, lid0, t13, x0b, x0i, x2, x8, x3, x4);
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
			let t20 = ib9d8264706583da6(l, lid0, t19, x0b, x0i, x2, 0i32 != 0, x3, x4);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21 = splat(7u32);
			let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			if any(&t23) {
				let t24 = i1358626e5535c7c0(l, lid0, t23, x0b, x0i, x1, x2);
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
					let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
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
					let t44 = i790417c59447db05(l, lid0, t43, x0b, x0i, x2, 0u32);
					let t45: R<1> = R([vmvnq_u32(t44[0])]);
					let t46: R<1> = R([vandq_u32(t43[0], t45[0])]);
					let mut t47: R<1> = t45;
					if any(&t46) {
						let t48 = i790417c59447db05(l, lid0, t46, x0b, x0i, x2, 1u32);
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
						let t60 = ib9d8264706583da6(l, lid0, t58, x0b, x0i, x2, 1i32 != 0, t59, t3);
						let t61: R<1> = R([vcgtq_u32(t60[0], t3[0])]);
						let t62 = ix_on(t58, t0);
						let t63 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t62, 120);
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
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 120);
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
						let t93 = i339e6a31214af85a(l, lid0, t77, x0b, x0i, t87);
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
						let t100 = i339e6a31214af85a(l, lid0, t77, x0b, x0i, t94);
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
				let t117 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t116, 120);
				let t118 = ix_on(t115, t0);
				let t119 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t118, 120);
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

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d692dfd4793cfb8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xknown`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d84e6dc1043f41c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<1> = R([x3[0]]);
	let t5 = t3 + cat_w(t4, Z1);
	x4 = lda_u32(t5, live);
	let t6 = splat(1u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9: R<1>;
		let t10 = bits(&t8);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i8407bdd35e619786(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t9 = i18615a5bb582f81a(l, lid0, t8, x0b, x0i, x2);
		}
		let t14 = splat(4294967295u32);
		let t15: R<1> = R([vcneq_u32(t9[0], t14[0])]);
		res = R([vbslq_u32(t8[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t16 = splat(2u32);
		let t17: R<1> = R([vceqq_u32(x4[0], t16[0])]);
		let t18 = ix_on(live, t1);
		let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 120);
		let t20 = splat(4u32);
		let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
		let t22: R<1> = R([t21[0]]);
		let t23 = t19 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, live);
		let t25 = splat(255u32);
		let t26: R<1> = R([vandq_u32(t24[0], t25[0])]);
		let t27 = ix_on(live, t1);
		let t28 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t27, 120);
		let t29: R<1> = R([vceqq_u32(t26[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(t17[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		{
			let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t31[0], t32[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t1);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t39 = [0u32; 16];
				let mut t40 = t36;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
					t39[j] = if t41 { u32::MAX } else { 0 };
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				t35 = i8923314ba697ade8(l, lid0, live, t34, x3);
			}
			res = R([vbslq_u32(live[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d994228bff00758(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(324u64);
	let t1 = Z1;
	let t2 = splat(x2);
	let t3 = ia1a11fd4cae6e899(l, lid0, live, t0, t1, t2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `ungiven_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0da99e0a977cf0bc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = ic8804ddb89aa1363(l, lid0, live, t0, t1, t2);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x7 = 0u32;
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			let t12 = idb16c44b2d552bb4(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15: R<1> = R([vcltq_u32(t14[0], x8[0])]);
			t13 = R([vandq_u32(t13[0], t15[0])]);
			if !any(&t13) { break; }
			let t16: R<1>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 16];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
			} else {
				let t21 = i831f1dd950df02ec(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t16[0]), vreinterpretq_s32_u32(t22[0]))]);
			let t24: R<1> = R([vandq_u32(t13[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = i55a993485f2ffb1e(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = R([vbslq_u32(t24[0], t27[0], t25[0])]);
			}
			let t28: R<1> = R([vandq_u32(t13[0], t25[0])]);
			{
				let t29 = Z1;
				res = R([vbslq_u32(t28[0], t29[0], res[0])]);
				live = R([vbicq_u32(live[0], t28[0])]);
			}
			let t30: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = R([vandq_u32(t13[0], live[0])]);
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = i82db13a05fa554d4(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[16 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						ieada0311f9031904(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				i08f29643d6b14a44(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = R([vbslq_u32(live[0], t45[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `span_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dbf0ffad259971c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x1 & (!x4.wrapping_sub(1u32))) as i64;
	let t0: i32;
	if ((x3) == (0u32)) {
		t0 = 0i32;
	} else {
		t0 = (x2 as i64).wrapping_sub(x5).checked_div(x4 as i64).unwrap_or(0) as i32;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut i32).write_unaligned(t0);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x3);
}

/// `kill_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2a76dc9c2b1481(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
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
				let t5 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t4, x9);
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

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e644c7e8d73d8d1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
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
			let t32 = i8397c2d7e5343f27(l, lid0, t28, x0, x1, x8, x9, x10, t31);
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
				let t47 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, x2, t44[j]);
				let t48: u64 = t47 as usize as u64;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = ia11c67cc13ec0d66(l, lid0, live, x0, x2, x3);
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

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e900f279c088b99(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i4be8b3c344c51e9f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i9275b3101f096f32(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `wave_map_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e9da8d894ebb6b6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1eb34e55893f8a91(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1eb34e55893f8a91(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_atomic_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ea53484ad1218db(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0))]);
	return res;
}

/// `wv_of_stratum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f0207200a8f3ad5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0: bool = x3 == 4294967295u32;
	if !t0 {
		let t1 = iee1d838fefbc5380(l, lid0, live, x0, x2);
		t0 = (x0.wrapping_add((t1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == x3;
	}
	res = t0;
	return res;
}

/// `chains_aggs_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f06bdeb8cf9277d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3ad4b05cecfc6649(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3ad4b05cecfc6649(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f21845251b93e01(l: &Launch, lid0: u32, x0: *const u8) -> u8 {
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) >= ((x0.wrapping_add(12usize) as *const u32).read_unaligned())) {
		(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
		res = 0u8;
		return res;
	}
	let t0 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	(x0.wrapping_add(8usize) as *mut u32).write_unaligned((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0 as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned();
	return res;
}

/// `layer_reading`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f2270566416fc3b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut [R<2>; 3]) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = i70182bbd39eccf8d(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 80);
		let t6 = ie6aa78922260993c(l, lid0, t1, t5, x3, x4, &mut (*x2));
		t2 = R([vbslq_u32(t1[0], t6[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f2e28f706a49eb1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 312);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = icb939895a888298b(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 312);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 312);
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

/// `own_alive`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f3ec00602b02d89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = splat(a1);
	x2 = R([vsubq_u32(x1[0], t0[0])]);
	let t1 = splat64(a2 as usize as u64);
	let t2 = i2af5ae17bf97d19d(l, lid0, live, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t7[j]);
				t8[j] = t10 as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = i04388703f7e34912(l, lid0, t3, t1, x2);
		}
		let t11 = splat(0i32 as u32);
		let t12: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t5[0]), vreinterpretq_s32_u32(t11[0]))]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f5955efebbba53e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		res = icfc42eae69312c46(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t25 = splat(64u32);
	let t26: R<1> = R([vmulq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([t26[0]]);
	let t28 = x4 + cat_w(t27, Z1);
	x7 = icfc42eae69312c46(l, lid0, live, t28, x6);
	let t29: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t30: R<1> = R([vaddq_u32(t29[0], t16[0])]);
	let t31: R<1> = R([vmulq_u32(t30[0], t25[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = x4 + cat_w(t32, Z1);
	x8 = icfc42eae69312c46(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<1> = R([t36[0]]);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f670d6835133b61(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10: R<1> = R([vaddq_u32(x10[0], t9[0])]);
				let t11: R<1> = R([t10[0]]);
				let t12 = x0 + cat_w(t11, Z1);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14: R<1> = R([vaddq_u32(x10[0], t13[0])]);
				let t15: R<1> = R([t14[0]]);
				let t16 = x0 + cat_w(t15, Z1);
				x13 = lda_u64(t16, live);
				let t17: R<1> = R([vcltq_u32(x6[0], x17[0])]);
				x18 = R([vshrq_n_u32::<31>(t17[0])]);
				let t18 = ne64(x13, splat64(0u64));
				x19 = R([vshrq_n_u32::<31>(t18[0])]);
				let t19: R<1> = R([vandq_u32(x18[0], x19[0])]);
				x20 = R([vandq_u32(t19[0], vdupq_n_u32(255))]);
				let t20: R<1> = R([vcneq_u32(x20[0], t4[0])]);
				let t21: R<1> = R([vandq_u32(t20[0], live[0])]);
				if any(&t21) {
					let t22 = splat(4u32);
					let t23: R<1> = R([vaddq_u32(x10[0], t22[0])]);
					let t24: R<1> = R([t23[0]]);
					let t25 = x0 + cat_w(t24, Z1);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = R([vandq_u32(x21[0], t26[0])]);
					let t27: R<1> = R([vcneq_u32(x22[0], t0[0])]);
					let mut t28 = Z1;
					let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
					let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
					{
						let t31 = splat(x8);
						t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
					}
					{
						t28 = R([vbslq_u32(t30[0], x10[0], t28[0])]);
					}
					x23 = t28;
					let t32: R<1> = R([x13[0]]);
					x24 = R([vaddq_u32(x23[0], t32[0])]);
					let t33 = splat(152u32);
					let t34: R<1> = R([vaddq_u32(x10[0], t33[0])]);
					let t35: R<1> = R([t34[0]]);
					let t36 = x0 + cat_w(t35, Z1);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38: R<1> = R([vaddq_u32(x10[0], t37[0])]);
					let t39: R<1> = R([t38[0]]);
					let t40 = x0 + cat_w(t39, Z1);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R([vshrq_n_u32::<31>(t41[0])]);
					let t42: R<1> = R([vcltq_u32(x6[0], x26[0])]);
					x28 = R([vshrq_n_u32::<31>(t42[0])]);
					let t43: R<1> = R([vandq_u32(x27[0], x28[0])]);
					x29 = R([vandq_u32(t43[0], vdupq_n_u32(255))]);
					let t44: R<1> = R([x25[0]]);
					x30 = R([vaddq_u32(x10[0], t44[0])]);
					let t45: R<1> = R([vcneq_u32(x29[0], t4[0])]);
					let mut t46 = Z1;
					let t47: R<1> = R([vandq_u32(live[0], t45[0])]);
					let t48: R<1> = R([vbicq_u32(live[0], t45[0])]);
					{
						t46 = R([vbslq_u32(t47[0], x30[0], t46[0])]);
					}
					{
						t46 = R([vbslq_u32(t48[0], x24[0], t46[0])]);
					}
					x31 = t46;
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
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t49 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t49[0])]);
		x37 = if8d8ed746820873a(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = if8d8ed746820873a(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `wv_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fd1b167d49e3a0e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i3efa102eeb2d1d20(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	loop {
		let t5 = splat(x6);
		let t6: R<1> = R([vcltq_u32(t5[0], x2[0])]);
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
		if !any(&t10) { break; }
		let t11 = splat(8u32);
		let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t13: R<1> = R([t12[0]]);
		let t14 = x0 + cat_w(t13, Z1);
		let t15 = lda_u32(t14, live);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t11[0], t17[0])]);
		let t19: R<1> = R([vmulq_u32(t16[0], t18[0])]);
		x5 = R([vaddq_u32(x5[0], t19[0])]);
		let t20 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `enc_clear`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fe257a76abe5928(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		(x0.wrapping_add((x1.wrapping_add(x3) as u64) as usize) as *mut u32).write_unaligned(0u32);
		x3 = x3.wrapping_add(4u32);
	}
}

/// `po_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10372b32934b8801(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x10] = [Z1; 3];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 128);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t6, 128);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 128);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		x4 = ibecb21b3fae94846(l, lid0, t5, x0, t7, t9, t10, t11);
		x5 = 0u32;
		let mut t12 = t5;
		loop {
			let t13 = splat(x5);
			let t14: R<1> = R([vcltq_u32(t13[0], x4[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = ix_on(t12, t0);
			let t16 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t15, 128);
			let t17 = ix_on(t12, t0);
			let t18 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 128);
			let t19 = splat64(((-1i32) as i64) as u64);
			let t20 = splat64(((-1i32) as i64) as u64);
			let t21 = splat64((x5 as i64) as u64);
			x6 = i9df262916e8be9a4(l, lid0, t12, x0, t16, t18, t19, t20, t21);
			let t22 = splat(4294967295u32);
			let t23: R<1> = R([vcneq_u32(x6[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t12[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = ix_on(t24, t0);
				let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 128);
				let t28 = cat_w(lo(x6), Z1);
				let t29 = ib50a72759a1b2530(l, lid0, t24, x0, t27, t28, &mut x7);
				let t30 = splat(1u32);
				let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
				t25 = R([vbslq_u32(t24[0], t31[0], t25[0])]);
			}
			let t32 = eq64(x7, x2);
			let t33: R<1> = R([vandq_u32(t25[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t12[0], t33[0])]);
			{
				let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t37 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
	}
	if any(&live) {
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 128);
			let t41 = splat(x8);
			let t42: R<1> = R([vcltq_u32(t41[0], t40[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let mut t43 = Z1;
			let t44 = shr64(x3, (x8 as u64) as u32);
			let t45 = splat(1u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47 = eq64(cat_w(t46, Z1), splat64(0u64));
			let t48: R<1> = R([vandq_u32(t38[0], t47[0])]);
			if any(&t48) {
				t43 = R([vorrq_u32(t43[0], t48[0])]);
			}
			let t49: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t43[0])]);
			if any(&t49) {
				x9 = 0u32;
				let t50 = splat(x8);
				x10 = i75885e4f90be2bba(l, lid0, t49, x0, x1b, x1i, t50);
				let mut t51 = t49;
				loop {
					let t52 = splat(x9);
					let t53: R<1> = R([vcltq_u32(t52[0], x10[0])]);
					t51 = R([vandq_u32(t51[0], t53[0])]);
					if !any(&t51) { break; }
					let t54 = splat(x8);
					let t55 = i94764b1c7976f3d1(l, lid0, t51, x0, x1b, x1i, t54, x9, &mut x11);
					let t56: R<1> = R([vceqq_u32(t55[0], t45[0])]);
					let t57 = eq64(x11, x2);
					let t58: R<1> = R([vandq_u32(t56[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t59[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t59[0])]);
					}
					let t61: R<1> = R([vandq_u32(t51[0], live[0])]);
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t51 = R([vandq_u32(t51[0], live[0])]);
				}
			}
			let t63: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t64 = x8;
			x8 = x8.wrapping_add(1u32);
			t38 = R([vandq_u32(t38[0], live[0])]);
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t65[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_filter_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i106fb84ebd7f47f9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(5u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i0ac7ec5f8c8604a3(l, lid0, live, x11, t19, x12, x10, x14, 5u32);
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x15[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ie9b6294900e29a40(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i2acb8f294f42495f(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z2;
				let t28: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t29: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t28) {
					let t30: R<2>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 32];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[16 + j] = (t35 >> 32) as u32;
						}
						t30 = core::mem::transmute::<[u32; 32], R<2>>(t32);
					} else {
						let t36 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
				}
				if any(&t29) {
					let t37: R<2>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 32];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[16 + j] = (t42 >> 32) as u32;
						}
						t37 = core::mem::transmute::<[u32; 32], R<2>>(t39);
					} else {
						let t43 = i23fa898e87babca6(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t37[r], t27[r])));
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t45[0])]);
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = ib3c4f3ec095e21f5(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 5u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i3ec192b50a160f87(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 5u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t54 = live;
				loop {
					let t55: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t56: R<1> = R([vcltq_u32(x22[0], t55[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
						let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t54, x18, x22);
					}
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = splat(1u32);
					let t63: R<1> = R([vaddq_u32(x22[0], t62[0])]);
					let t64 = x22;
					x22 = t63;
				}
				let mut t65: bool = 5u32 == 1u32;
				if !t65 {
					t65 = 5u32 == 2u32;
				}
				let t66: R<1> = R([vmvnq_u32(x17[0])]);
				let t67: R<1> = R([vandq_u32(vdupq_n_u32(if t65 { u32::MAX } else { 0 }), t66[0])]);
				let t68 = Z1;
				let t69: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				{
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 32];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t77: u64 = t76 as usize as u64;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						let t78 = i23fa898e87babca6(l, lid0, t71, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t72 = splat64(t78 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t71, t72, 328u32, x21);
				}
				let mut t79: bool = 5u32 == 1u32;
				if !t79 {
					t79 = 5u32 == 2u32;
				}
				let t80: R<1> = R([vmvnq_u32(x17[0])]);
				let t81: R<1> = R([vandq_u32(vdupq_n_u32(if t79 { u32::MAX } else { 0 }), t80[0])]);
				let t82: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t83: R<1> = R([vandq_u32(t81[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				let mut t85: R<1> = t83;
				if any(&t84) {
					let t86: R<1>;
					let t87 = bits(&t84);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
						let mut t89 = [0u32; 16];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t88[j]);
							t89[j] = if t91 { u32::MAX } else { 0 };
						}
						t86 = core::mem::transmute::<[u32; 16], R<1>>(t89);
					} else {
						t86 = if83438c425ead4a2(l, lid0, t84, x11, x15);
					}
					t85 = R([vbslq_u32(t84[0], t86[0], t85[0])]);
				}
				let t92: R<1> = R([vandq_u32(live[0], t85[0])]);
				{
					let t93: R<2>;
					let t94 = bits(&t92);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 32];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t98: u64 = t97 as usize as u64;
							t95[j] = t98 as u32;
							t95[16 + j] = (t98 >> 32) as u32;
						}
						t93 = core::mem::transmute::<[u32; 32], R<2>>(t95);
					} else {
						let t99 = i23fa898e87babca6(l, lid0, t92, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t93 = splat64(t99 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t92, t93, 376u32, x21);
				}
				let t100: R<1> = R([vmvnq_u32(x17[0])]);
				let t101: R<1> = R([vandq_u32(vdupq_n_u32(if 5u32 == 2u32 { u32::MAX } else { 0 }), t100[0])]);
				let mut t102 = Z1;
				let t103: R<1> = R([vandq_u32(live[0], t101[0])]);
				let t104: R<1> = R([vbicq_u32(live[0], t101[0])]);
				if any(&t103) {
					let t105: R<2>;
					let t106 = bits(&t103);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 32];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t110: u64 = t109 as usize as u64;
							t107[j] = t110 as u32;
							t107[16 + j] = (t110 >> 32) as u32;
						}
						t105 = core::mem::transmute::<[u32; 32], R<2>>(t107);
					} else {
						let t111 = i23fa898e87babca6(l, lid0, t103, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t105 = splat64(t111 as usize as u64);
					}
					let t112 = i0c41a96dff000c77(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
					t102 = R([vbslq_u32(t103[0], t112[0], t102[0])]);
				}
				{
					t102 = R([vbslq_u32(t104[0], t68[0], t102[0])]);
				}
				x23 = t102;
				let t113: R<1> = R([vcneq_u32(x23[0], t68[0])]);
				let t114: R<1> = R([vandq_u32(live[0], t113[0])]);
				{
					let t115: R<2>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let mut t117 = [0u32; 32];
						let mut t118 = t116;
						while t118 != 0 {
							let j = t118.trailing_zeros() as usize;
							t118 &= t118 - 1;
							let t119 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t120: u64 = t119 as usize as u64;
							t117[j] = t120 as u32;
							t117[16 + j] = (t120 >> 32) as u32;
						}
						t115 = core::mem::transmute::<[u32; 32], R<2>>(t117);
					} else {
						let t121 = i23fa898e87babca6(l, lid0, t114, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t115 = splat64(t121 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t114, t115, 336u32, x23);
				}
			}
		}
	}
}

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1076c85d08a18ff8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = Z1;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1087f0cebe2c78ff(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = splat(0i32 as u32);
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x8 = i270dee02b6e87822(l, lid0, live, t5, x5);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x8[0], t7[0])]);
		t6 = R([vandq_u32(t6[0], t8[0])]);
		if !any(&t6) { break; }
		let mut t9 = Z1;
		let t10: R<1>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
			let t17: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i51349644ca46459e(l, lid0, t6, t20, x8);
		}
		let t21: R<1> = R([vmvnq_u32(t10[0])]);
		let t22: R<1> = R([vandq_u32(t6[0], t21[0])]);
		if any(&t22) {
			t9 = R([vorrq_u32(t9[0], t22[0])]);
		}
		let t23: R<1> = R([vbicq_u32(vandq_u32(t6[0], live[0]), t9[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t24, 288);
			let t26 = sx64(x3);
			let t27 = sx64(x4);
			let t28 = x7;
			x7 = R([vsubq_u32(x7[0], t23[0])]);
			let t29 = sx64(t28);
			let t30 = cat_w(lo(x2), Z1);
			let t31 = cat_w(lo(x8), Z1);
			i62d8f00039284d42(l, lid0, t23, x1b, x1i, 2u32, t25, t30, t26, t27, t29, t31);
			let mut t32 = t23;
			loop {
				x9 = i548dc8ed27a3044b(l, lid0, t32, x0b, x0i, x1b, x1i, x8, &mut (*x6));
				let t33: R<1> = R([vcneq_u32(x9[0], t7[0])]);
				let t34: R<1> = R([vandq_u32(t32[0], t33[0])]);
				{
					res = R([vbslq_u32(t34[0], x9[0], res[0])]);
					live = R([vbicq_u32(live[0], t34[0])]);
				}
				t32 = R([vandq_u32(t32[0], live[0])]);
				if any(&t32) {
					let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t32 = R([vandq_u32(t32[0], t35[0])]);
				}
				if !any(&t32) { break; }
			}
		}
		let t36: R<1> = R([vandq_u32(t6[0], live[0])]);
		let t37: R<1>;
		let t38 = bits(&t36);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i3f69060f908daa37(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t39[j], t40[j]);
				t41[j] = vgetq_lane_u32::<0>(t43[0]);
			}
			t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
		} else {
			let t44: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
			let t45: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
			let t46 = cat_w(lo(t44), lo(t45));
			let t47 = splat64(x0b as usize as u64) + t46;
			let t48 = cat_w(lo(t47), hi(t47));
			t37 = i4cd3f952feb2586f(l, lid0, t36, t48, x5, x8);
		}
		x8 = R([vbslq_u32(t36[0], t37[0], x8[0])]);
		t6 = R([vandq_u32(t6[0], live[0])]);
	}
	if any(&live) {
		let t49 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t49[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_page_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a583c461c60f83(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z1;
		let t7 = words1(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z1);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z2;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], x2_w[r], t9[r])));
		}
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], x4[r], t9[r])));
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[16 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z1;
			let t24 = words1(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<1> = R([x2_w[0]]);
			let t26: R<1> = R([vsubq_u32(t23[0], t25[0])]);
			let t27 = words1(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z1;
			let t31 = words1(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z1;
			let t33: R<1> = R([vceqq_u32(t30[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `phase_parts`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10ba40fc0199e1c1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: *const u8, x4: u32) {
	let mut x6 = [[0u8; 48]; 16];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z1; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x4);
	let t1 = i6c86c6ff5c793c7f(l, lid0, live, x1b, x1i, t0);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	x5_0 = ld_u32((t1.as_ptr() as *const u8) as *const u8, t3, 24);
	let t4 = ix_on(live, t2);
	x5_4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(4) as *const u8, t4, 24);
	let t5 = ix_on(live, t2);
	x5_8 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 24);
	let t6 = ix_on(live, t2);
	x5_12 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 24);
	let t7 = ix_on(live, t2);
	x5_16 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 24);
	let t8 = ix_on(live, t2);
	x5_20 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(20) as *const u8, t8, 24);
	let t9 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t10 = i3432fcb324aa684d(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t11 = words1(t2);
	stj_u64(live, t10, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t11[j] as usize * 48));
	let t12 = i04dc1a215280acfd(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t13 = i04dc1a215280acfd(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t14 = t12 - t13;
	let t15 = words1(t2);
	stj_u64(live, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 48));
	let t16 = cat_w(lo(x5_12), Z1);
	let t17 = words1(t2);
	stj_u64(live, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 48));
	let t18 = cat_w(lo(x5_16), Z1);
	let t19 = words1(t2);
	stj_u64(live, t18, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t19[j] as usize * 48));
	let t20 = cat_w(lo(x5_8), Z1);
	let t21 = words1(t2);
	stj_u64(live, t20, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 48));
	let t22 = cat_w(lo(x5_20), Z1);
	let t23 = words1(t2);
	stj_u64(live, t22, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t23[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t24 = ib8f6ffb1bfcd4b89(l, lid0, live, x3);
		let t25 = ix_on(live, t2);
		let t26 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t25, 48);
		let t27 = splat(t24);
		i86775277cdb3258d(l, lid0, live, x3, t27, t0, x7, t26);
		let t28 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `sk_sat_mul`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10d091c8a05d7d02(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	x2 = shr64(x0, 32u64 as u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vandq_u32(x0[0], t0[0])]);
	x3 = cat_w(lo(t1), Z1);
	x4 = shr64(x1, 32u64 as u32);
	let t2: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t2), Z1);
	let t3 = ne64(x2, splat64(0u64));
	let t4 = ne64(x4, splat64(0u64));
	let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat64(18446744073709551615u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = x2 * x5;
		let t9 = x3 * x4;
		x6 = t8 + t9;
		let t10 = lt64(splat64(4294967295u64), x6);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t12 = splat64(18446744073709551615u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t11[0], t12[r], res[r])));
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			x7 = x3 * x5;
			let t13 = shl64(x6, 32u64 as u32);
			x8 = x7 + t13;
			let t14 = lt64(x8, x7);
			let mut t15 = Z2;
			let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
			let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
			{
				let t18 = splat64(18446744073709551615u64);
				t15 = R(core::array::from_fn(|r| vbslq_u32(t16[0], t18[r], t15[r])));
			}
			{
				t15 = R(core::array::from_fn(|r| vbslq_u32(t17[0], x8[r], t15[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_ascii`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10dfb54ebaf6a1b2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	x4 = idac1e0f63776b4cc(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x5[0], x4[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([x5[0]]);
		let t5 = x0 + cat_w(t4, Z1);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t2[0], t8[0])]);
		{
			let t10 = splat(4294967295u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t12 = splat(1u32);
		let t13: R<1> = R([vaddq_u32(x5[0], t12[0])]);
		let t14 = x5;
		x5 = t13;
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rec_a`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10f917c933bdc701(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 192);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `intern_made_hash_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1100bc9be5bf09fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x14 = [[0u8; 24]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i2854445ffed4a333(l, lid0, live, t11);
		x13 = x10.wrapping_add((x11.wrapping_add(324usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(x13);
		let t15 = i57de2074f2a1343e(l, lid0, live, x11, t13, t14, x14.as_mut_ptr() as *const u8, 0u32);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t18 = iac1c2d6aa023604e(l, lid0, live, x14.as_mut_ptr() as *const u8, 0u32);
			x15 = i6b5e2acd802532ec(l, lid0, live, t12.as_ptr(), x14.as_mut_ptr() as *const u8, 0u32, t18);
			let t19 = splat(4294967295u32);
			let t20: R<1> = R([vcneq_u32(x15[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t22 = cat_w(lo(x15), Z1);
				let t23: R<1> = R([vmlaq_u32(vdupq_n_u32(x13.wrapping_mul(16u32).wrapping_add(384u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
				let t24 = words1(t23);
				stj_u64(t21, t22, |j| (x11 as *mut u8).add(t24[j] as usize * 1));
			}
		}
	}
}

