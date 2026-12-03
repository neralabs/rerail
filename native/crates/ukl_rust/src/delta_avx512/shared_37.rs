//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id071a1642b1af1bf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<1>) -> R<1> {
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
		let t6 = id81b0da1aaf04284(l, lid0, t0, x1b, x1i, x2, t5);
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let mut t11 = [0u32; 32];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t9[16 + j] as u64) << 32 | t9[j] as u64, (t10[16 + j] as u64) << 32 | t10[j] as u64);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[16 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t11);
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
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t27 = [0u32; 16];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t26[j] as usize).wrapping_mul(4)));
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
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
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
					let mut t51 = [0u32; 32];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a0, t50[j], x10);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					let t55 = splat64(a0 as usize as u64);
					let t56 = splat(x10);
					t48 = ida10d64194e4ab8c(l, lid0, t40, t55, t47, t56);
				}
				let t57 = splat(x10);
				let t58 = id81b0da1aaf04284(l, lid0, t40, x1b, x1i, x2, t57);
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
					let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t66 = [0u32; 16];
					let mut t67 = t64;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), a0, t65[j]);
						t66[j] = t68 as u32;
					}
					t63 = core::mem::transmute::<[u32; 16], R<1>>(t66);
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

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id092bc5219ac56b3(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i3fb7dcb080539139(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x3 = i503ec0dac976738b(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id094901ab8849f23(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = ie4743477d8f67540(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t9[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t10 = splat(3u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
			t9 = R([vandq_u32(t9[0], live[0])]);
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = R([vandq_u32(t9[0], t11[0])]);
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			t12 = ic5da7aa68a294e57(l, lid0, live, x0b, x0i, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0c4f8aefb42bb3a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = splat64(0i64 as u64);
	x4 = i01db6121af90ccc3(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z1;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t3[0])]);
		if !any(&t0) { break; }
		let t4: R<1> = R([vceqq_u32(x4[0], x2[0])]);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		if any(&t5) {
			t1 = R([vorrq_u32(t1[0], t5[0])]);
		}
		let t6: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		if any(&t6) {
			let t7: R<1>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t11 = [0u32; 16];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = core::mem::transmute::<[u32; 16], R<1>>(t11);
			} else {
				t7 = i84ba200539be6069(l, lid0, t6, x0, x4);
			}
			let t14: R<1> = R([vandq_u32(t6[0], t7[0])]);
			{
				let t15 = x3 + splat64(1i64 as u64);
				let t16 = x3;
				x3 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], x3[r])));
			}
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		let t18: R<1>;
		let t19 = bits(&t17);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = vgetq_lane_u32::<0>(t25[0]);
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t18 = i9aa1d53949db50ef(l, lid0, t17, x0, x1, x4);
		}
		x4 = t18;
	}
	res = x3;
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id11e8c81a2e6e6b9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = i3a009b85300785f3(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = i9746db4fcee249a6(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t13[0], x6[0])]);
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = R([vandq_u32(t14[0], t15[0])]);
		if !any(&t14) { break; }
		let t16: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t17: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<1>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i37864869d0862691(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(x8[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t14[0], t27[0])]);
		{
			let t29 = splat(0i32 as u32);
			res = R([vbslq_u32(t28[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		let t30: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<1> = R([vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36: R<1> = R([vsubq_u32(x8[0], t35[0])]);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
					let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
					let mut t41 = [0u32; 32];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[16 + j] = (t44 >> 32) as u32;
					}
					t37 = core::mem::transmute::<[u32; 32], R<2>>(t41);
				} else {
					let t45 = splat(x10);
					t37 = ida10d64194e4ab8c(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = i3a009b85300785f3(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = R([vbslq_u32(t31[0], t48[0], x9[0])]);
				let t49: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t30[0], x9[0])]);
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<1>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<2>, [u32; 32]>(t53);
					let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t58 = [0u32; 16];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = core::mem::transmute::<[u32; 16], R<1>>(t58);
				} else {
					t54 = icf1759c879d72208(l, lid0, t51, t53, x7);
				}
				res = R([vbslq_u32(t51[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t14[0], live[0])]);
		let t62 = splat(1u32);
		let t63: R<1> = R([vaddq_u32(x7[0], t62[0])]);
		x7 = R([vandq_u32(t63[0], x6[0])]);
		t14 = R([vandq_u32(t14[0], live[0])]);
	}
	res
}

/// `wv_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id17566fa036f6862(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = R([vandq_u32(x5[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	x7 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x8 = R([vandq_u32(t2[0], t0[0])]);
	let t3: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], x2[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t5 = splat(6u32);
		let t6: R<1> = R([vceqq_u32(x7[0], t5[0])]);
		let t7: R<1> = R([vceqq_u32(x6[0], t0[0])]);
		let t8: R<1> = R([vorrq_u32(t6[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			let t12 = Z1;
			t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
		}
		if any(&t11) {
			let t13 = splat(4u32);
			let t14: R<1> = R([vaddq_u32(t13[0], x6[0])]);
			let t15: R<1>;
			let t16 = bits(&t11);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x3, t17[j], t18[j]);
					t19[j] = t21;
				}
				t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				let t22 = splat64(x3 as usize as u64);
				t15 = i5eb6b67aede8ef98(l, lid0, t11, t22, x4, t14);
			}
			let t23 = ix_on(t11, t15);
			let t24 = ld_u32(x3 as *const u8, t23, 1);
			t9 = R([vbslq_u32(t11[0], t24[0], t9[0])]);
		}
		x9 = t9;
		let t25: R<2>;
		let t26 = bits(&live);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t32 = [0u32; 32];
			let mut t33 = t26;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i3869d1f6d01309a5(l, lid0, splat(u32::MAX), x0, ((t27[16 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, ((t28[16 + j] as u64) << 32 | t28[j] as u64) as i64, t29[j], t30[j], t31[j]);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
			}
			t25 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			t25 = i1bbcb10ecf4a725e(l, lid0, live, x0, x1, x2, x7, x9, x8);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_digests_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id17aab0d465c8866(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i2c9bed2bcd406934(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ifaf1a6fbb6f826b8(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	i318060ae086acfb8(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1e6d6f514178b21(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i034dcc8d62770ea2(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `wave_head_settle_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1f1e07e68b9b42a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7f4a136e325143d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7f4a136e325143d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22ba007aeb83b19(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5f0fe974c520be0a(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id234be6466ef1d32(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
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
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 88);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i019732591ee018c1(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i79be5bd5b616780b(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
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
				let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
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
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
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
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 88);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 16], R<1>>(t69);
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
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = ic9a523ed66b3970c(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t86);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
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
				let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t102 = [0u32; 16];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t110 = [0u32; 16];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 16], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t118 = [0u32; 16];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 16], R<1>>(t118);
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

/// `wave_source_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2583d5c0bed7509(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iaa87880ec7c1763d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iaa87880ec7c1763d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2cae2631114fa6e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ecb3c4445ceaac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id337e5d18bab02fa(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z1; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x2[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = i134db8613b1ab0de(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = R([vsubq_u32(t12[0], t14[0])]);
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = R([vbslq_u32(t3[0], t16[0], x2[0])]);
		let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
		for j in 0..16 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18: R<1> = R([vceqq_u32(x5[0], t0[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			t6 = R([vorrq_u32(t6[0], t19[0])]);
		}
		let t20: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23: R<1> = R([vtstq_u32(t22[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t25, 200);
				let t27: R<1> = R([vcneq_u32(t26[0], t0[0])]);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(t24[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(t24[0], t27[0])]);
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 16];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
					} else {
						let t38: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t39: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = i046cb95311d890c8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44: R<1> = R([vmulq_u32(t43[0], t33[0])]);
					let t45 = splat(648u32);
					let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
					let t47: R<1> = R([t46[0]]);
					let t48 = t32 + cat_w(t47, Z1);
					let t49 = lda_u64(t48, t29);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t49[r], t28[r])));
				}
				{
					let t50 = splat64(0u64);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t50[r], t28[r])));
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52: R<1> = R([vandq_u32(t24[0], t51[0])]);
				if any(&t52) {
					let t53: R<1> = R([vaddq_u32(x1[0], x5[0])]);
					x1 = R([vbslq_u32(t52[0], t53[0], x1[0])]);
					t6 = R([vorrq_u32(t6[0], t52[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t24[0], live[0]), t6[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<2>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t62 = [0u32; 32];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[16 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[16 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 32], R<2>>(t62);
					} else {
						t58 = ib078bf246a262a09(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 32];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[16 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = i238eace50ba912d6(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t83 = [0u32; 16];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[16 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t83);
					} else {
						t79 = i3e5aa0d5c66006d2(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87: R<1> = R([vmulq_u32(t86[0], t79[0])]);
					let t88: R<1> = R([t87[0]]);
					let t89 = x6 + cat_w(t88, Z1);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92: R<1> = R([vcneq_u32(x9[0], t0[0])]);
						t91 = R([vandq_u32(t91[0], t92[0])]);
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95: R<1> = R([vaddq_u32(t94[0], x9[0])]);
						let t96 = splat(1u32);
						let t97: R<1> = R([vsubq_u32(t95[0], t96[0])]);
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t98, 200);
						let t100: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t101: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = i16f14f12fbf91981(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107: R<1> = R([vceqq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t91[0], t107[0])]);
						{
							let t109 = x1;
							x1 = R([vsubq_u32(x1[0], t108[0])]);
						}
						let t110: R<1> = R([vandq_u32(t91[0], live[0])]);
						if any(&t110) {
							let t111 = ix_on(t110, t10);
							let t112 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t111, 80);
							let t113: R<1> = R([vsubq_u32(x9[0], t96[0])]);
							let t114: R<1> = R([vmulq_u32(t86[0], t113[0])]);
							let t115: R<1> = R([t114[0]]);
							let t116 = x8 + cat_w(t115, Z1);
							let t117 = t112 + t116;
							let t118 = lda_u32(t117, t110);
							x9 = R([vbslq_u32(t110[0], t118[0], x9[0])]);
						}
					}
					t6 = R([vorrq_u32(t6[0], t54[0])]);
				}
			}
			let t119: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t6[0])]);
			if any(&t119) {
				let t120 = ix_on(t119, t1);
				let t121 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t120, 200);
				let t122: R<1> = R([vcneq_u32(t121[0], t0[0])]);
				let t123: R<1> = R([vandq_u32(t119[0], t122[0])]);
				let mut t124: R<1> = t122;
				if any(&t123) {
					let t125: R<1>;
					let t126 = bits(&t123);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t128 = [0u32; 16];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = ifdb46eb232545f15(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t127[j]);
							t128[j] = if t130 { u32::MAX } else { 0 };
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t128);
					} else {
						let t131: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t132: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t133 = cat_w(lo(t131), lo(t132));
						let t134 = splat64(x0b as usize as u64) + t133;
						let t135 = cat_w(lo(t134), hi(t134));
						t125 = i5cfdf426c8e07e88(l, lid0, t123, t135, x4);
					}
					let t136: R<1> = R([vmvnq_u32(t125[0])]);
					t124 = R([vbslq_u32(t123[0], t136[0], t124[0])]);
				}
				let t137: R<1> = R([vandq_u32(t119[0], t124[0])]);
				if any(&t137) {
					t6 = R([vorrq_u32(t6[0], t137[0])]);
				}
				let t138: R<1> = R([vbicq_u32(vandq_u32(t119[0], live[0]), t6[0])]);
				if any(&t138) {
					let t139: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
					let t140: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
					let t141 = cat_w(lo(t139), lo(t140));
					let t142 = splat64(x0b as usize as u64) + t141;
					let t143 = cat_w(lo(t142), hi(t142));
					let t144 = i75180a13d187a678(l, lid0, t138, t143, t9.as_ptr() as *const u8, 0u32);
					let t145: R<1> = R([vandq_u32(t138[0], t144[0])]);
					if any(&t145) {
						let t146 = ix_on(t145, t1);
						let t147 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t146, 200);
						let t148 = ix_on(t145, t1);
						let t149 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t148, 200);
						let t150: R<1> = R([vsubq_u32(t147[0], t149[0])]);
						let t151: R<1> = R([vaddq_u32(x1[0], t150[0])]);
						x1 = R([vbslq_u32(t145[0], t151[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t145[0])]);
					}
					let t152: R<1> = R([vbicq_u32(vandq_u32(t138[0], live[0]), t6[0])]);
					if any(&t152) {
						let t153 = ix_on(t152, t1);
						let t154 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t153, 200);
						let t155: R<1> = R([vceqq_u32(t154[0], t0[0])]);
						let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
						if any(&t156) {
							let t157: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t156[0], t157[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t156[0])]);
						}
						let t158: R<1> = R([vbicq_u32(vandq_u32(t152[0], live[0]), t6[0])]);
						if any(&t158) {
							x10 = t0;
							let mut t159 = t158;
							loop {
								let t160 = ix_on(t159, t1);
								let t161 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t160, 200);
								let t162: R<1> = R([vcltq_u32(x10[0], t161[0])]);
								let t163 = ix_on(t159, t10);
								let t164 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t163, 80);
								let t165: R<1> = R([vcltq_u32(x10[0], t164[0])]);
								let t166: R<1> = R([vandq_u32(t162[0], t165[0])]);
								let t167: R<1> = R([vandq_u32(t159[0], t166[0])]);
								let mut t168: R<1> = t166;
								if any(&t167) {
									let t169 = ix_on(t167, t10);
									let t170 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t169, 80);
									let t171: R<1> = R([x10[0]]);
									let t172 = t170 + cat_w(t171, Z1);
									let t173 = lda_u8(t172, t167);
									let t174: R<1>;
									let t175 = bits(&t167);
									if t175.count_ones() <= 2 {
										let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
										let mut t177 = [0u32; 16];
										let mut t178 = t175;
										while t178 != 0 {
											let j = t178.trailing_zeros() as usize;
											t178 &= t178 - 1;
											let t179 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t176[j]);
											t177[j] = t179;
										}
										t174 = core::mem::transmute::<[u32; 16], R<1>>(t177);
									} else {
										let t180: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t181: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t182 = cat_w(lo(t180), lo(t181));
										let t183 = splat64(x0b as usize as u64) + t182;
										let t184 = cat_w(lo(t183), hi(t183));
										t174 = i046cb95311d890c8(l, lid0, t167, t184, x10);
									}
									let t185: R<1> = R([vceqq_u32(t173[0], t174[0])]);
									t168 = R([vbslq_u32(t167[0], t185[0], t168[0])]);
								}
								t159 = R([vandq_u32(t159[0], t168[0])]);
								if !any(&t159) { break; }
								let t186 = x10;
								x10 = R([vsubq_u32(x10[0], t159[0])]);
							}
							let t187 = ix_on(t158, t1);
							let t188 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t187, 200);
							let t189: R<1> = R([vceqq_u32(x10[0], t188[0])]);
							let t190: R<1> = R([vandq_u32(t158[0], t189[0])]);
							if any(&t190) {
								let t191 = ix_on(t190, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t191, 80);
								let t192 = ix_on(t190, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t192, 80);
								let mut t193 = t190;
								loop {
									let t194: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t193 = R([vandq_u32(t193[0], t194[0])]);
									if !any(&t193) { break; }
									let t195: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t195[0], vdupq_n_s32(-1))]);
									let t196: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t197: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t198 = cat_w(lo(t196), lo(t197));
									let t199 = splat64(x0b as usize as u64) + t198;
									let t200 = cat_w(lo(t199), hi(t199));
									let t201 = i16f14f12fbf91981(l, lid0, t193, t200, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t202 = splat(0i32 as u32);
									let t203: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t201[0]), vreinterpretq_s32_u32(t202[0]))]);
									let t204: R<1> = R([vandq_u32(t193[0], t203[0])]);
									{
										let t205 = splat(1u32);
										let t206: R<1> = R([vaddq_u32(x13[0], t205[0])]);
										x11 = R([vbslq_u32(t204[0], t206[0], x11[0])]);
									}
									let t207: R<1> = R([vbicq_u32(t193[0], t203[0])]);
									{
										x12 = R([vbslq_u32(t207[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t208 = ix_on(t190, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t208, 80);
								let mut t209 = t190;
								loop {
									let t210: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t209 = R([vandq_u32(t209[0], t210[0])]);
									if !any(&t209) { break; }
									let t211: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t211[0], vdupq_n_s32(-1))]);
									let t212: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t213: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t214 = cat_w(lo(t212), lo(t213));
									let t215 = splat64(x0b as usize as u64) + t214;
									let t216 = cat_w(lo(t215), hi(t215));
									let t217 = i16f14f12fbf91981(l, lid0, t209, t216, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t218 = splat(0i32 as u32);
									let t219: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t217[0]), vreinterpretq_s32_u32(t218[0]))]);
									let t220: R<1> = R([vandq_u32(t209[0], t219[0])]);
									{
										let t221 = splat(1u32);
										let t222: R<1> = R([vaddq_u32(x15[0], t221[0])]);
										x11 = R([vbslq_u32(t220[0], t222[0], x11[0])]);
									}
									let t223: R<1> = R([vbicq_u32(t209[0], t219[0])]);
									{
										x12 = R([vbslq_u32(t223[0], x15[0], x12[0])]);
									}
								}
								let t224: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t225: R<1> = R([vaddq_u32(x1[0], t224[0])]);
								x1 = R([vbslq_u32(t190[0], t225[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t190[0])]);
							}
							let t226: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t6[0])]);
							if any(&t226) {
								x16 = t4;
								x17 = 0u32;
								let t227: R<1>;
								let t228 = bits(&t226);
								if t228.count_ones() <= 2 {
									let mut t229 = [0u32; 16];
									let mut t230 = t228;
									while t230 != 0 {
										let j = t230.trailing_zeros() as usize;
										t230 &= t230 - 1;
										let t231: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t232 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t231);
										t229[j] = t232;
									}
									t227 = core::mem::transmute::<[u32; 16], R<1>>(t229);
								} else {
									t227 = i1d154bedb7f4de09(l, lid0, t226, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t227;
								let mut t233 = t226;
								loop {
									let t234 = splat(x17);
									let t235: R<1> = R([vcltq_u32(t234[0], x18[0])]);
									let t236: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t237: R<1> = R([vandq_u32(t235[0], t236[0])]);
									t233 = R([vandq_u32(t233[0], t237[0])]);
									if !any(&t233) { break; }
									let mut t238 = Z1;
									let t239: R<2>;
									let t240 = bits(&t233);
									if t240.count_ones() <= 2 {
										let mut t241 = [0u32; 32];
										let mut t242 = t240;
										while t242 != 0 {
											let j = t242.trailing_zeros() as usize;
											t242 &= t242 - 1;
											let t243: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t244 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t243, x17);
											let t245: u64 = t244 as usize as u64;
											t241[j] = t245 as u32;
											t241[16 + j] = (t245 >> 32) as u32;
										}
										t239 = core::mem::transmute::<[u32; 32], R<2>>(t241);
									} else {
										t239 = i8c672693af5a6bcf(l, lid0, t233, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t239;
									let t246 = addrs_w(x19, t233);
									let t247 = x19 + splat64(4u64);
									let t248: [usize; 16] = core::array::from_fn(|j| t246[j].wrapping_add(4u64 as u64 as usize));
									let t249 = ldj_u32(|j| (t248[j] as *const u8) as *const u8);
									let t250 = splat(2u32);
									let t251: R<1> = R([vceqq_u32(t249[0], t250[0])]);
									let t252 = x19 + splat64(0u64);
									let t253: [usize; 16] = core::array::from_fn(|j| t246[j].wrapping_add(0u64 as u64 as usize));
									let t254 = ldj_u32(|j| (t253[j] as *const u8) as *const u8);
									let t255 = ix_on(t233, t1);
									let t256 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t255, 200);
									let t257: R<1> = R([vcgeq_u32(t254[0], t256[0])]);
									x20 = R([vandq_u32(t251[0], t257[0])]);
									x21 = 0u32;
									let mut t258 = t233;
									loop {
										let t259 = ix_on(t258, t1);
										let t260 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t259, 200);
										let t261 = splat(x21);
										let t262: R<1> = R([vcltq_u32(t261[0], t260[0])]);
										let t263: R<1> = R([vandq_u32(t262[0], x20[0])]);
										t258 = R([vandq_u32(t258[0], t263[0])]);
										if !any(&t258) { break; }
										let t264: R<1>;
										let t265 = bits(&t258);
										if t265.count_ones() <= 2 {
											let t266 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
											let mut t267 = [0u32; 16];
											let mut t268 = t265;
											while t268 != 0 {
												let j = t268.trailing_zeros() as usize;
												t268 &= t268 - 1;
												let t269 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t266[16 + j] as u64) << 32 | t266[j] as u64) as usize as *const u8, x21);
												t267[j] = t269;
											}
											t264 = core::mem::transmute::<[u32; 16], R<1>>(t267);
										} else {
											let t270 = splat(x21);
											t264 = i71630803d8011a34(l, lid0, t258, x19, t270);
										}
										let t271: R<1>;
										let t272 = bits(&t258);
										if t272.count_ones() <= 2 {
											let mut t273 = [0u32; 16];
											let mut t274 = t272;
											while t274 != 0 {
												let j = t274.trailing_zeros() as usize;
												t274 &= t274 - 1;
												let t275 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t273[j] = t275;
											}
											t271 = core::mem::transmute::<[u32; 16], R<1>>(t273);
										} else {
											let t276: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t277: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t278 = cat_w(lo(t276), lo(t277));
											let t279 = splat64(x0b as usize as u64) + t278;
											let t280 = cat_w(lo(t279), hi(t279));
											let t281 = splat(x21);
											t271 = i046cb95311d890c8(l, lid0, t258, t280, t281);
										}
										let t282: R<1> = R([vceqq_u32(t264[0], t271[0])]);
										x20 = R([vbslq_u32(t258[0], t282[0], x20[0])]);
										let t283: R<1> = R([vandq_u32(t258[0], live[0])]);
										let t284 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t285: R<1> = R([vmvnq_u32(x20[0])]);
									let t286: R<1> = R([vandq_u32(t233[0], t285[0])]);
									if any(&t286) {
										t238 = R([vorrq_u32(t238[0], t286[0])]);
									}
									let t287: R<1> = R([vbicq_u32(vandq_u32(t233[0], live[0]), t238[0])]);
									if any(&t287) {
										let t288: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t289: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t290 = cat_w(lo(t288), lo(t289));
										let t291 = splat64(x0b as usize as u64) + t290;
										let t292 = cat_w(lo(t291), hi(t291));
										i051cfe7b6ad0aa6e(l, lid0, t287, t292, x19);
										let t293 = ix_on(t287, t1);
										let t294 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t293, 200);
										let t295 = ix_on(t287, t1);
										let t296 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t295, 200);
										let t297: R<1> = R([vsubq_u32(t294[0], t296[0])]);
										x16 = R([vbslq_u32(t287[0], t297[0], x16[0])]);
									}
									let t298: R<1> = R([vandq_u32(t233[0], live[0])]);
									let t299 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t300: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t301 = ix_on(t226, t1);
								let t302 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t301, 200);
								let t303 = splat(1u32);
								let t304: R<1> = R([vceqq_u32(t302[0], t303[0])]);
								let t305: R<1> = R([vandq_u32(t300[0], t304[0])]);
								let t306 = ix_on(t226, t10);
								let t307 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t306, 80);
								let t308 = ne64(t307, splat64(0u64));
								let t309: R<1> = R([vandq_u32(t305[0], t308[0])]);
								let t310 = ix_on(t226, t10);
								let t311 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t310, 80);
								let t312 = splat(2u32);
								let t313: R<1> = R([vcneq_u32(t311[0], t312[0])]);
								let t314: R<1> = R([vandq_u32(t309[0], t313[0])]);
								let t315: R<1> = R([vandq_u32(t226[0], t314[0])]);
								if any(&t315) {
									let t316 = ix_on(t315, t10);
									let t317 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t316, 80);
									let t318: R<1>;
									let t319 = bits(&t315);
									if t319.count_ones() <= 2 {
										let mut t320 = [0u32; 16];
										let mut t321 = t319;
										while t321 != 0 {
											let j = t321.trailing_zeros() as usize;
											t321 &= t321 - 1;
											let t322 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t320[j] = t322;
										}
										t318 = core::mem::transmute::<[u32; 16], R<1>>(t320);
									} else {
										let t323: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t324: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t325 = cat_w(lo(t323), lo(t324));
										let t326 = splat64(x0b as usize as u64) + t325;
										let t327 = cat_w(lo(t326), hi(t326));
										t318 = i046cb95311d890c8(l, lid0, t315, t327, t0);
									}
									let t328: R<2>;
									let t329 = bits(&t315);
									if t329.count_ones() <= 2 {
										let t330 = core::mem::transmute::<R<2>, [u32; 32]>(t317);
										let t331 = core::mem::transmute::<R<1>, [u32; 16]>(t318);
										let mut t332 = [0u32; 32];
										let mut t333 = t329;
										while t333 != 0 {
											let j = t333.trailing_zeros() as usize;
											t333 &= t333 - 1;
											let t334 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t330[16 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8, t331[j]);
											let t335: u64 = t334 as usize as u64;
											t332[j] = t335 as u32;
											t332[16 + j] = (t335 >> 32) as u32;
										}
										t328 = core::mem::transmute::<[u32; 32], R<2>>(t332);
									} else {
										t328 = i227c51ba3514b5aa(l, lid0, t315, t317, t318);
									}
									x22 = t328;
									let t336 = addrs_w(x22, t315);
									let t337 = ne64(x22, splat64(0u64));
									let t338: R<1> = R([vandq_u32(t315[0], t337[0])]);
									if any(&t338) {
										let t339: R<2>;
										let t340 = bits(&t338);
										if t340.count_ones() <= 2 {
											let mut t341 = [0u32; 32];
											let mut t342 = t340;
											while t342 != 0 {
												let j = t342.trailing_zeros() as usize;
												t342 &= t342 - 1;
												let t343 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t344: u64 = t343 as u64;
												t341[j] = t344 as u32;
												t341[16 + j] = (t344 >> 32) as u32;
											}
											t339 = core::mem::transmute::<[u32; 32], R<2>>(t341);
										} else {
											let t345: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t346: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t347 = cat_w(lo(t345), lo(t346));
											let t348 = splat64(x0b as usize as u64) + t347;
											let t349 = cat_w(lo(t348), hi(t348));
											t339 = i238eace50ba912d6(l, lid0, t338, t349, 0u32);
										}
										let t350 = icba029c2629288b7(l, lid0, t338, x22, t339);
										let t351 = ix_on(t338, t10);
										let t352 = ld_u32((t350.as_ptr() as *const u8) as *const u8, t351, 8);
										x23_0 = R([vbslq_u32(t338[0], t352[0], x23_0[0])]);
										let t353 = ix_on(t338, t10);
										let t354 = ld_u32((t350.as_ptr() as *const u8).wrapping_add(4) as *const u8, t353, 8);
										x23_4 = R([vbslq_u32(t338[0], t354[0], x23_4[0])]);
										let t355: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t338[0], t355[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t356: R<1>;
								let t357 = bits(&t226);
								if t357.count_ones() <= 2 {
									let mut t358 = [0u32; 16];
									let mut t359 = t357;
									while t359 != 0 {
										let j = t359.trailing_zeros() as usize;
										t359 &= t359 - 1;
										let t360: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t361 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t360);
										t358[j] = t361;
									}
									t356 = core::mem::transmute::<[u32; 16], R<1>>(t358);
								} else {
									t356 = i1d154bedb7f4de09(l, lid0, t226, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t356;
								let mut t362 = t226;
								loop {
									let t363 = splat(x24);
									let t364: R<1> = R([vcltq_u32(t363[0], x25[0])]);
									let t365: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t366: R<1> = R([vandq_u32(t364[0], t365[0])]);
									t362 = R([vandq_u32(t362[0], t366[0])]);
									if !any(&t362) { break; }
									let mut t367 = Z1;
									let t368: R<2>;
									let t369 = bits(&t362);
									if t369.count_ones() <= 2 {
										let mut t370 = [0u32; 32];
										let mut t371 = t369;
										while t371 != 0 {
											let j = t371.trailing_zeros() as usize;
											t371 &= t371 - 1;
											let t372: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t373 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t372, x24);
											let t374: u64 = t373 as usize as u64;
											t370[j] = t374 as u32;
											t370[16 + j] = (t374 >> 32) as u32;
										}
										t368 = core::mem::transmute::<[u32; 32], R<2>>(t370);
									} else {
										t368 = i8c672693af5a6bcf(l, lid0, t362, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t368;
									let t375 = addrs_w(x26, t362);
									let t376 = x26 + splat64(4u64);
									let t377: [usize; 16] = core::array::from_fn(|j| t375[j].wrapping_add(4u64 as u64 as usize));
									let t378 = ldj_u32(|j| (t377[j] as *const u8) as *const u8);
									let t379: R<1> = R([vceqq_u32(t378[0], t0[0])]);
									let t380 = x26 + splat64(0u64);
									let t381: [usize; 16] = core::array::from_fn(|j| t375[j].wrapping_add(0u64 as u64 as usize));
									let t382 = ldj_u32(|j| (t381[j] as *const u8) as *const u8);
									let t383 = ix_on(t362, t1);
									let t384 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t383, 200);
									let t385: R<1> = R([vceqq_u32(t382[0], t384[0])]);
									x27 = R([vandq_u32(t379[0], t385[0])]);
									x28 = 0u32;
									let mut t386 = t362;
									loop {
										let t387 = ix_on(t386, t1);
										let t388 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t387, 200);
										let t389 = splat(x28);
										let t390: R<1> = R([vcltq_u32(t389[0], t388[0])]);
										let t391: R<1> = R([vandq_u32(t390[0], x27[0])]);
										t386 = R([vandq_u32(t386[0], t391[0])]);
										if !any(&t386) { break; }
										let t392: R<1>;
										let t393 = bits(&t386);
										if t393.count_ones() <= 2 {
											let t394 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
											let mut t395 = [0u32; 16];
											let mut t396 = t393;
											while t396 != 0 {
												let j = t396.trailing_zeros() as usize;
												t396 &= t396 - 1;
												let t397 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t394[16 + j] as u64) << 32 | t394[j] as u64) as usize as *const u8, x28);
												t395[j] = t397;
											}
											t392 = core::mem::transmute::<[u32; 16], R<1>>(t395);
										} else {
											let t398 = splat(x28);
											t392 = i71630803d8011a34(l, lid0, t386, x26, t398);
										}
										let t399: R<1>;
										let t400 = bits(&t386);
										if t400.count_ones() <= 2 {
											let mut t401 = [0u32; 16];
											let mut t402 = t400;
											while t402 != 0 {
												let j = t402.trailing_zeros() as usize;
												t402 &= t402 - 1;
												let t403 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t401[j] = t403;
											}
											t399 = core::mem::transmute::<[u32; 16], R<1>>(t401);
										} else {
											let t404: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t405: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t406 = cat_w(lo(t404), lo(t405));
											let t407 = splat64(x0b as usize as u64) + t406;
											let t408 = cat_w(lo(t407), hi(t407));
											let t409 = splat(x28);
											t399 = i046cb95311d890c8(l, lid0, t386, t408, t409);
										}
										let t410: R<1> = R([vceqq_u32(t392[0], t399[0])]);
										x27 = R([vbslq_u32(t386[0], t410[0], x27[0])]);
										let t411: R<1> = R([vandq_u32(t386[0], live[0])]);
										let t412 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t413: R<1> = R([vmvnq_u32(x27[0])]);
									let t414: R<1> = R([vandq_u32(t362[0], t413[0])]);
									if any(&t414) {
										t367 = R([vorrq_u32(t367[0], t414[0])]);
									}
									let t415: R<1> = R([vbicq_u32(vandq_u32(t362[0], live[0]), t367[0])]);
									if any(&t415) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t416 = t415;
										loop {
											let t417 = ix_on(t416, t1);
											let t418 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t417, 200);
											let t419 = splat(x30);
											let t420: R<1> = R([vcltq_u32(t419[0], t418[0])]);
											t416 = R([vandq_u32(t416[0], t420[0])]);
											if !any(&t416) { break; }
											let t421 = ix_on(t416, t10);
											let t422 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t421, 80);
											let t423: R<2>;
											let t424 = bits(&t416);
											if t424.count_ones() <= 2 {
												let mut t425 = [0u32; 32];
												let mut t426 = t424;
												while t426 != 0 {
													let j = t426.trailing_zeros() as usize;
													t426 &= t426 - 1;
													let t427 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t428: u64 = t427 as u64;
													t425[j] = t428 as u32;
													t425[16 + j] = (t428 >> 32) as u32;
												}
												t423 = core::mem::transmute::<[u32; 32], R<2>>(t425);
											} else {
												let t429: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
												let t430: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
												let t431 = cat_w(lo(t429), lo(t430));
												let t432 = splat64(x0b as usize as u64) + t431;
												let t433 = cat_w(lo(t432), hi(t432));
												t423 = i238eace50ba912d6(l, lid0, t416, t433, x30);
											}
											let t434: R<2>;
											let t435 = bits(&t416);
											if t435.count_ones() <= 2 {
												let t436 = core::mem::transmute::<R<2>, [u32; 32]>(t422);
												let t437 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
												let t438 = core::mem::transmute::<R<2>, [u32; 32]>(t423);
												let mut t439 = [0u32; 32];
												let mut t440 = t435;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t436[16 + j] as u64) << 32 | t436[j] as u64) as usize as *const u8, 0u32, (t437[16 + j] as u64) << 32 | t437[j] as u64, (t438[16 + j] as u64) << 32 | t438[j] as u64);
													let t442: u64 = t441;
													t439[j] = t442 as u32;
													t439[16 + j] = (t442 >> 32) as u32;
												}
												t434 = core::mem::transmute::<[u32; 32], R<2>>(t439);
											} else {
												t434 = i9746db4fcee249a6(l, lid0, t416, t422, 0u32, x29, t423);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t416[0], t434[r], x29[r])));
											let t443: R<1> = R([vandq_u32(t416[0], live[0])]);
											let t444 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t445 = ix_on(t415, t10);
										let t446 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t445, 80);
										let t447: R<2>;
										let t448 = bits(&t415);
										if t448.count_ones() <= 2 {
											let t449 = core::mem::transmute::<R<2>, [u32; 32]>(t446);
											let t450 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
											let mut t451 = [0u32; 32];
											let mut t452 = t448;
											while t452 != 0 {
												let j = t452.trailing_zeros() as usize;
												t452 &= t452 - 1;
												let t453 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t449[16 + j] as u64) << 32 | t449[j] as u64) as usize as *const u8, 0u32, x24, (t450[16 + j] as u64) << 32 | t450[j] as u64);
												let t454: u64 = t453;
												t451[j] = t454 as u32;
												t451[16 + j] = (t454 >> 32) as u32;
											}
											t447 = core::mem::transmute::<[u32; 32], R<2>>(t451);
										} else {
											t447 = ic27d7adb93d375ca(l, lid0, t415, t446, 0u32, x24, x29);
										}
										let t455: R<1> = R([t447[0]]);
										x16 = R([vbslq_u32(t415[0], t455[0], x16[0])]);
									}
									let t456: R<1> = R([vandq_u32(t362[0], live[0])]);
									let t457 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t458: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t459 = Z1;
								let t460: R<1> = R([vandq_u32(t226[0], t458[0])]);
								let t461: R<1> = R([vbicq_u32(t226[0], t458[0])]);
								{
									t459 = R([vbslq_u32(t460[0], x5[0], t459[0])]);
								}
								{
									t459 = R([vbslq_u32(t461[0], x16[0], t459[0])]);
								}
								let t462: R<1> = R([vaddq_u32(x1[0], t459[0])]);
								x1 = R([vbslq_u32(t226[0], t462[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t463: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id34baf1b13d2aa31(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = i134db8613b1ab0de(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t23, 200);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 200);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t26[0], t30[0])]);
	let t32: R<1> = R([vorrq_u32(t22[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36: R<1> = R([vtstq_u32(t35[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t38, 200);
			let t40: R<1> = R([vceqq_u32(t39[0], t25[0])]);
			let t41: R<1> = R([vandq_u32(t37[0], t40[0])]);
			{
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			let t42: R<1> = R([vandq_u32(t37[0], live[0])]);
			if any(&t42) {
				let t43: R<1>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 16];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t45[j] = t47;
					}
					t43 = core::mem::transmute::<[u32; 16], R<1>>(t45);
				} else {
					let t48: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t49: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = i046cb95311d890c8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54: R<1> = R([vcltq_u32(t43[0], t53[0])]);
				let mut t55 = Z2;
				let t56: R<1> = R([vandq_u32(t42[0], t54[0])]);
				let t57: R<1> = R([vbicq_u32(t42[0], t54[0])]);
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<1>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 16];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t62[j] = t64;
						}
						t60 = core::mem::transmute::<[u32; 16], R<1>>(t62);
					} else {
						let t65: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t66: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = i046cb95311d890c8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t60[0])]);
					let t72 = splat(648u32);
					let t73: R<1> = R([vaddq_u32(t72[0], t71[0])]);
					let t74: R<1> = R([t73[0]]);
					let t75 = t59 + cat_w(t74, Z1);
					let t76 = lda_u64(t75, t56);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t56[0], t76[r], t55[r])));
				}
				{
					let t77 = splat64(0u64);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t77[r], t55[r])));
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79: R<1> = R([vandq_u32(t42[0], t78[0])]);
				{
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t42[0], live[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words1(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t85[j] as usize * 200));
					let t86: R<2>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t90 = [0u32; 32];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t88[16 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[16 + j] = (t93 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 32], R<2>>(t90);
					} else {
						t86 = ib078bf246a262a09(l, lid0, t80, x3, x4);
					}
					let t94 = words1(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 200));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<2>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 32];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[16 + j] = (t102 >> 32) as u32;
						}
						t97 = core::mem::transmute::<[u32; 32], R<2>>(t99);
					} else {
						let t103: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t104: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = i238eace50ba912d6(l, lid0, t80, t107, 0u32);
					}
					let t108: R<1>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
						let t111 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t112 = [0u32; 16];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t110[16 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = core::mem::transmute::<[u32; 16], R<1>>(t112);
					} else {
						t108 = i3e5aa0d5c66006d2(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116: R<1> = R([vmulq_u32(t115[0], t108[0])]);
					let t117: R<1> = R([t116[0]]);
					let t118 = x3 + cat_w(t117, Z1);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words1(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t121[j] as usize * 200));
					let t122 = words1(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t122[j] as usize * 200));
					live = R([vbicq_u32(live[0], t80[0])]);
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t123, 200);
			let t125: R<1> = R([vcneq_u32(t124[0], t25[0])]);
			let t126: R<1> = R([vandq_u32(live[0], t125[0])]);
			let mut t127: R<1> = t125;
			if any(&t126) {
				let t128: R<1>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t131 = [0u32; 16];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = ifdb46eb232545f15(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
				} else {
					let t134: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t135: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t136 = cat_w(lo(t134), lo(t135));
					let t137 = splat64(x0b as usize as u64) + t136;
					let t138 = cat_w(lo(t137), hi(t137));
					t128 = i5cfdf426c8e07e88(l, lid0, t126, t138, x1);
				}
				let t139: R<1> = R([vmvnq_u32(t128[0])]);
				t127 = R([vbslq_u32(t126[0], t139[0], t127[0])]);
			}
			let t140: R<1> = R([vandq_u32(live[0], t127[0])]);
			if any(&t140) {
				let t141 = ix_on(t140, t0);
				let t142 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t141, 200);
				let t143 = words1(t0);
				stj_u32(t140, t142, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t143[j] as usize * 200));
				live = R([vbicq_u32(live[0], t140[0])]);
			}
			if any(&live) {
				let t144: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
				let t145: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
				let t146 = cat_w(lo(t144), lo(t145));
				let t147 = splat64(x0b as usize as u64) + t146;
				let t148 = cat_w(lo(t147), hi(t147));
				let t149 = i75180a13d187a678(l, lid0, live, t148, t3.as_ptr() as *const u8, 0u32);
				let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
				{
					live = R([vbicq_u32(live[0], t150[0])]);
				}
				if any(&live) {
					let t151 = ix_on(live, t0);
					let t152 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t151, 200);
					let t153: R<1> = R([vceqq_u32(t152[0], t25[0])]);
					let t154: R<1> = R([vandq_u32(live[0], t153[0])]);
					{
						live = R([vbicq_u32(live[0], t154[0])]);
					}
					if any(&live) {
						x5 = t25;
						let mut t155 = live;
						loop {
							let t156 = ix_on(t155, t0);
							let t157 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t156, 200);
							let t158: R<1> = R([vcltq_u32(x5[0], t157[0])]);
							let t159 = ix_on(t155, t6);
							let t160 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t159, 80);
							let t161: R<1> = R([vcltq_u32(x5[0], t160[0])]);
							let t162: R<1> = R([vandq_u32(t158[0], t161[0])]);
							let t163: R<1> = R([vandq_u32(t155[0], t162[0])]);
							let mut t164: R<1> = t162;
							if any(&t163) {
								let t165 = ix_on(t163, t6);
								let t166 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t165, 80);
								let t167: R<1> = R([x5[0]]);
								let t168 = t166 + cat_w(t167, Z1);
								let t169 = lda_u8(t168, t163);
								let t170: R<1>;
								let t171 = bits(&t163);
								if t171.count_ones() <= 2 {
									let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
									let mut t173 = [0u32; 16];
									let mut t174 = t171;
									while t174 != 0 {
										let j = t174.trailing_zeros() as usize;
										t174 &= t174 - 1;
										let t175 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t172[j]);
										t173[j] = t175;
									}
									t170 = core::mem::transmute::<[u32; 16], R<1>>(t173);
								} else {
									let t176: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t177: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t178 = cat_w(lo(t176), lo(t177));
									let t179 = splat64(x0b as usize as u64) + t178;
									let t180 = cat_w(lo(t179), hi(t179));
									t170 = i046cb95311d890c8(l, lid0, t163, t180, x5);
								}
								let t181: R<1> = R([vceqq_u32(t169[0], t170[0])]);
								t164 = R([vbslq_u32(t163[0], t181[0], t164[0])]);
							}
							t155 = R([vandq_u32(t155[0], t164[0])]);
							if !any(&t155) { break; }
							let t182 = x5;
							x5 = R([vsubq_u32(x5[0], t155[0])]);
						}
						x6 = 0u32;
						let mut t183 = live;
						loop {
							let mut t184 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t185 = ix_on(t183, t0);
								let t186 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t185, 200);
								t184 = R([vcltq_u32(x5[0], t186[0])]);
							}
							t183 = R([vandq_u32(t183[0], t184[0])]);
							if !any(&t183) { break; }
							let mut t187 = Z1;
							let mut t188 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t189 = ix_on(t183, t0);
								let t190 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t189, 200);
								let t191 = splat(1u32);
								t188 = R([vceqq_u32(t190[0], t191[0])]);
							}
							let t192 = ix_on(t183, t6);
							let t193 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t192, 80);
							let t194 = ne64(t193, splat64(0u64));
							let t195: R<1> = R([vandq_u32(t188[0], t194[0])]);
							let t196 = ix_on(t183, t6);
							let t197 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t196, 80);
							let t198: R<1> = R([vcneq_u32(t197[0], t16[0])]);
							let t199: R<1> = R([vandq_u32(t195[0], t198[0])]);
							let t200: R<1> = R([vandq_u32(t183[0], t199[0])]);
							if any(&t200) {
								let t201 = ix_on(t200, t6);
								let t202 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t201, 80);
								let t203: R<1>;
								let t204 = bits(&t200);
								if t204.count_ones() <= 2 {
									let mut t205 = [0u32; 16];
									let mut t206 = t204;
									while t206 != 0 {
										let j = t206.trailing_zeros() as usize;
										t206 &= t206 - 1;
										let t207 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t205[j] = t207;
									}
									t203 = core::mem::transmute::<[u32; 16], R<1>>(t205);
								} else {
									let t208: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t209: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t210 = cat_w(lo(t208), lo(t209));
									let t211 = splat64(x0b as usize as u64) + t210;
									let t212 = cat_w(lo(t211), hi(t211));
									t203 = i046cb95311d890c8(l, lid0, t200, t212, t25);
								}
								let t213: R<2>;
								let t214 = bits(&t200);
								if t214.count_ones() <= 2 {
									let t215 = core::mem::transmute::<R<2>, [u32; 32]>(t202);
									let t216 = core::mem::transmute::<R<1>, [u32; 16]>(t203);
									let mut t217 = [0u32; 32];
									let mut t218 = t214;
									while t218 != 0 {
										let j = t218.trailing_zeros() as usize;
										t218 &= t218 - 1;
										let t219 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t215[16 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8, t216[j]);
										let t220: u64 = t219 as usize as u64;
										t217[j] = t220 as u32;
										t217[16 + j] = (t220 >> 32) as u32;
									}
									t213 = core::mem::transmute::<[u32; 32], R<2>>(t217);
								} else {
									t213 = i227c51ba3514b5aa(l, lid0, t200, t202, t203);
								}
								x7 = t213;
								let t221 = addrs_w(x7, t200);
								let t222 = ne64(x7, splat64(0u64));
								let t223: R<1> = R([vandq_u32(t200[0], t222[0])]);
								if any(&t223) {
									let t224: R<2>;
									let t225 = bits(&t223);
									if t225.count_ones() <= 2 {
										let mut t226 = [0u32; 32];
										let mut t227 = t225;
										while t227 != 0 {
											let j = t227.trailing_zeros() as usize;
											t227 &= t227 - 1;
											let t228 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t229: u64 = t228 as u64;
											t226[j] = t229 as u32;
											t226[16 + j] = (t229 >> 32) as u32;
										}
										t224 = core::mem::transmute::<[u32; 32], R<2>>(t226);
									} else {
										let t230: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t231: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t232 = cat_w(lo(t230), lo(t231));
										let t233 = splat64(x0b as usize as u64) + t232;
										let t234 = cat_w(lo(t233), hi(t233));
										t224 = i238eace50ba912d6(l, lid0, t223, t234, 0u32);
									}
									let t235 = icba029c2629288b7(l, lid0, t223, x7, t224);
									let t236 = ix_on(t223, t6);
									let t237 = ld_u32((t235.as_ptr() as *const u8) as *const u8, t236, 8);
									x8_0 = R([vbslq_u32(t223[0], t237[0], x8_0[0])]);
									let t238 = ix_on(t223, t6);
									let t239 = ld_u32((t235.as_ptr() as *const u8).wrapping_add(4) as *const u8, t238, 8);
									x8_4 = R([vbslq_u32(t223[0], t239[0], x8_4[0])]);
									let t240 = splat(5u32);
									let t241 = words1(t0);
									stj_u32(t223, t240, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t241[j] as usize * 200));
									let t242 = x7 + splat64(136u64);
									let t243: [usize; 16] = core::array::from_fn(|j| t221[j].wrapping_add(136u64 as u64 as usize));
									let t244 = ix_on(t223, t6);
									let t245 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 80);
									let t246 = t242 - t245;
									let t247: u64 = 1i64 as u64;
									let t248 = splat(t247 as u32);
									let t249 = splat((t247 >> 32) as u32);
									let (mut t250xl, mut t250xh, mut t250yl, mut t250yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t250xl.as_mut_ptr().add(0), t246[0]); vst1q_u32(t250xh.as_mut_ptr().add(0), t246[1]); vst1q_u32(t250yl.as_mut_ptr().add(0), t248[0]); vst1q_u32(t250yh.as_mut_ptr().add(0), t249[0]);
									for j in 0..16 { let q = (((t250xh[j] as u64) << 32 | t250xl[j] as u64) as i64).checked_div(((t250yh[j] as u64) << 32 | t250yl[j] as u64) as i64).unwrap_or(0) as u64; t250xl[j] = q as u32; t250xh[j] = (q >> 32) as u32; }
									let t251: R<1> = R([vld1q_u32(t250xl.as_ptr().add(0))]);
									let t252: R<1> = R([vld1q_u32(t250xh.as_ptr().add(0))]);
									let t253 = cat_w(t251, t252);
									let t254: R<1> = R([t253[0]]);
									let t255 = words1(t0);
									stj_u32(t223, t254, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t255[j] as usize * 200));
									let t256 = words1(t0);
									stj_u32(t223, x8_0, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t256[j] as usize * 200));
									let t257 = words1(t0);
									stj_u32(t223, x8_4, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t257[j] as usize * 200));
									live = R([vbicq_u32(live[0], t223[0])]);
								}
							}
							let t258: R<1> = R([vbicq_u32(vandq_u32(t183[0], live[0]), t187[0])]);
							if any(&t258) {
								x9 = 0u32;
								let t259: R<1>;
								let t260 = bits(&t258);
								if t260.count_ones() <= 2 {
									let mut t261 = [0u32; 16];
									let mut t262 = t260;
									while t262 != 0 {
										let j = t262.trailing_zeros() as usize;
										t262 &= t262 - 1;
										let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t264 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t263);
										t261[j] = t264;
									}
									t259 = core::mem::transmute::<[u32; 16], R<1>>(t261);
								} else {
									t259 = i1d154bedb7f4de09(l, lid0, t258, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t259;
								let mut t265 = t258;
								loop {
									let t266 = splat(x9);
									let t267: R<1> = R([vcltq_u32(t266[0], x10[0])]);
									t265 = R([vandq_u32(t265[0], t267[0])]);
									if !any(&t265) { break; }
									let mut t268 = Z1;
									let t269: R<2>;
									let t270 = bits(&t265);
									if t270.count_ones() <= 2 {
										let mut t271 = [0u32; 32];
										let mut t272 = t270;
										while t272 != 0 {
											let j = t272.trailing_zeros() as usize;
											t272 &= t272 - 1;
											let t273: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t274 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t273, x9);
											let t275: u64 = t274 as usize as u64;
											t271[j] = t275 as u32;
											t271[16 + j] = (t275 >> 32) as u32;
										}
										t269 = core::mem::transmute::<[u32; 32], R<2>>(t271);
									} else {
										t269 = i8c672693af5a6bcf(l, lid0, t265, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t269;
									let t276 = addrs_w(x11, t265);
									let t277 = x11 + splat64(0u64);
									let t278: [usize; 16] = core::array::from_fn(|j| t276[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t278[j] as *const u8) as *const u8);
									let t279 = x11 + splat64(4u64);
									let t280: [usize; 16] = core::array::from_fn(|j| t276[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t280[j] as *const u8) as *const u8);
									let t281: R<1>;
									if ((x6) == (0u32)) {
										let t282: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t283 = ix_on(t265, t0);
										let t284 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t283, 200);
										let t285: R<1> = R([vcgeq_u32(x12[0], t284[0])]);
										let t286: R<1> = R([vandq_u32(t282[0], t285[0])]);
										t281 = R([vshrq_n_u32::<31>(t286[0])]);
									} else {
										let t287: R<1> = R([vceqq_u32(x13[0], t25[0])]);
										let t288 = ix_on(t265, t0);
										let t289 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t288, 200);
										let t290: R<1> = R([vceqq_u32(x12[0], t289[0])]);
										let t291: R<1> = R([vandq_u32(t287[0], t290[0])]);
										t281 = R([vshrq_n_u32::<31>(t291[0])]);
									}
									x14 = R([vtstq_u32(t281[0], t281[0])]);
									x15 = 0u32;
									let mut t292 = t265;
									loop {
										let t293 = ix_on(t292, t0);
										let t294 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t293, 200);
										let t295 = splat(x15);
										let t296: R<1> = R([vcltq_u32(t295[0], t294[0])]);
										let t297: R<1> = R([vandq_u32(t296[0], x14[0])]);
										t292 = R([vandq_u32(t292[0], t297[0])]);
										if !any(&t292) { break; }
										let t298: R<1>;
										let t299 = bits(&t292);
										if t299.count_ones() <= 2 {
											let t300 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
											let mut t301 = [0u32; 16];
											let mut t302 = t299;
											while t302 != 0 {
												let j = t302.trailing_zeros() as usize;
												t302 &= t302 - 1;
												let t303 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t300[16 + j] as u64) << 32 | t300[j] as u64) as usize as *const u8, x15);
												t301[j] = t303;
											}
											t298 = core::mem::transmute::<[u32; 16], R<1>>(t301);
										} else {
											let t304 = splat(x15);
											t298 = i71630803d8011a34(l, lid0, t292, x11, t304);
										}
										let t305: R<1>;
										let t306 = bits(&t292);
										if t306.count_ones() <= 2 {
											let mut t307 = [0u32; 16];
											let mut t308 = t306;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t307[j] = t309;
											}
											t305 = core::mem::transmute::<[u32; 16], R<1>>(t307);
										} else {
											let t310: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t311: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t312 = cat_w(lo(t310), lo(t311));
											let t313 = splat64(x0b as usize as u64) + t312;
											let t314 = cat_w(lo(t313), hi(t313));
											let t315 = splat(x15);
											t305 = i046cb95311d890c8(l, lid0, t292, t314, t315);
										}
										let t316: R<1> = R([vceqq_u32(t298[0], t305[0])]);
										x14 = R([vbslq_u32(t292[0], t316[0], x14[0])]);
										let t317: R<1> = R([vandq_u32(t292[0], live[0])]);
										let t318 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t319: R<1> = R([vmvnq_u32(x14[0])]);
									let t320: R<1> = R([vandq_u32(t265[0], t319[0])]);
									if any(&t320) {
										t268 = R([vorrq_u32(t268[0], t320[0])]);
									}
									let t321: R<1> = R([vbicq_u32(vandq_u32(t265[0], live[0]), t268[0])]);
									if any(&t321) {
										if ((x6) == (0u32)) {
											let t322 = splat(4u32);
											let t323 = words1(t0);
											stj_u32(t321, t322, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t323[j] as usize * 200));
											let t324: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t325: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t326 = cat_w(lo(t324), lo(t325));
											let t327 = splat64(x0b as usize as u64) + t326;
											let t328 = cat_w(lo(t327), hi(t327));
											i051cfe7b6ad0aa6e(l, lid0, t321, t328, x11);
											live = R([vbicq_u32(live[0], t321[0])]);
										}
										let t329: R<1> = R([vbicq_u32(vandq_u32(t321[0], live[0]), t268[0])]);
										if any(&t329) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t330 = t329;
											loop {
												let t331 = ix_on(t330, t0);
												let t332 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t331, 200);
												let t333 = splat(x17);
												let t334: R<1> = R([vcltq_u32(t333[0], t332[0])]);
												t330 = R([vandq_u32(t330[0], t334[0])]);
												if !any(&t330) { break; }
												let t335 = ix_on(t330, t6);
												let t336 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t335, 80);
												let t337: R<2>;
												let t338 = bits(&t330);
												if t338.count_ones() <= 2 {
													let mut t339 = [0u32; 32];
													let mut t340 = t338;
													while t340 != 0 {
														let j = t340.trailing_zeros() as usize;
														t340 &= t340 - 1;
														let t341 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t342: u64 = t341 as u64;
														t339[j] = t342 as u32;
														t339[16 + j] = (t342 >> 32) as u32;
													}
													t337 = core::mem::transmute::<[u32; 32], R<2>>(t339);
												} else {
													let t343: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t344: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t345 = cat_w(lo(t343), lo(t344));
													let t346 = splat64(x0b as usize as u64) + t345;
													let t347 = cat_w(lo(t346), hi(t346));
													t337 = i238eace50ba912d6(l, lid0, t330, t347, x17);
												}
												let t348: R<2>;
												let t349 = bits(&t330);
												if t349.count_ones() <= 2 {
													let t350 = core::mem::transmute::<R<2>, [u32; 32]>(t336);
													let t351 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
													let t352 = core::mem::transmute::<R<2>, [u32; 32]>(t337);
													let mut t353 = [0u32; 32];
													let mut t354 = t349;
													while t354 != 0 {
														let j = t354.trailing_zeros() as usize;
														t354 &= t354 - 1;
														let t355 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t350[16 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, 0u32, (t351[16 + j] as u64) << 32 | t351[j] as u64, (t352[16 + j] as u64) << 32 | t352[j] as u64);
														let t356: u64 = t355;
														t353[j] = t356 as u32;
														t353[16 + j] = (t356 >> 32) as u32;
													}
													t348 = core::mem::transmute::<[u32; 32], R<2>>(t353);
												} else {
													t348 = i9746db4fcee249a6(l, lid0, t330, t336, 0u32, x16, t337);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t330[0], t348[r], x16[r])));
												let t357: R<1> = R([vandq_u32(t330[0], live[0])]);
												let t358 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t359 = ix_on(t329, t6);
											let t360 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t359, 80);
											let t361: R<2>;
											let t362 = bits(&t329);
											if t362.count_ones() <= 2 {
												let t363 = core::mem::transmute::<R<2>, [u32; 32]>(t360);
												let t364 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
												let mut t365 = [0u32; 32];
												let mut t366 = t362;
												while t366 != 0 {
													let j = t366.trailing_zeros() as usize;
													t366 &= t366 - 1;
													let t367 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t363[16 + j] as u64) << 32 | t363[j] as u64) as usize as *const u8, 0u32, x9, (t364[16 + j] as u64) << 32 | t364[j] as u64);
													let t368: u64 = t367;
													t365[j] = t368 as u32;
													t365[16 + j] = (t368 >> 32) as u32;
												}
												t361 = core::mem::transmute::<[u32; 32], R<2>>(t365);
											} else {
												t361 = ic27d7adb93d375ca(l, lid0, t329, t360, 0u32, x9, x16);
											}
											x18 = t361;
											let t369 = splat(1u32);
											let t370 = words1(t0);
											stj_u32(t329, t369, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t370[j] as usize * 200));
											let t371 = splat(x9);
											let t372 = words1(t0);
											stj_u32(t329, t371, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t372[j] as usize * 200));
											let t373 = shr64(x18, 32u64 as u32);
											let t374: R<1> = R([t373[0]]);
											let t375 = words1(t0);
											stj_u32(t329, t374, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t375[j] as usize * 200));
											let t376 = ix_on(t329, t0);
											let t377 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t376, 200);
											let t378: R<1> = R([x18[0]]);
											let t379: R<1> = R([vaddq_u32(t377[0], t378[0])]);
											let t380 = words1(t0);
											stj_u32(t329, t379, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t380[j] as usize * 200));
											live = R([vbicq_u32(live[0], t329[0])]);
										}
									}
									let t381: R<1> = R([vandq_u32(t265[0], live[0])]);
									let t382 = x9;
									x9 = x9.wrapping_add(1u32);
									t265 = R([vandq_u32(t265[0], live[0])]);
								}
							}
							let t383: R<1> = R([vandq_u32(t183[0], live[0])]);
							let t384 = x6;
							x6 = x6.wrapping_add(1u32);
							t183 = R([vandq_u32(t183[0], live[0])]);
						}
						if any(&live) {
							let t385: R<1> = R([vceqq_u32(x5[0], t25[0])]);
							let t386: R<1> = R([vandq_u32(live[0], t385[0])]);
							{
								live = R([vbicq_u32(live[0], t386[0])]);
							}
							if any(&live) {
								let t387 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t387, 80);
								let t388 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t388, 80);
								let mut t389 = live;
								loop {
									let t390: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t389 = R([vandq_u32(t389[0], t390[0])]);
									if !any(&t389) { break; }
									let t391: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t391[0], vdupq_n_s32(-1))]);
									let t392: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t393: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t394 = cat_w(lo(t392), lo(t393));
									let t395 = splat64(x0b as usize as u64) + t394;
									let t396 = cat_w(lo(t395), hi(t395));
									let t397 = i16f14f12fbf91981(l, lid0, t389, t396, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t398 = splat(0i32 as u32);
									let t399: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t397[0]), vreinterpretq_s32_u32(t398[0]))]);
									let t400: R<1> = R([vandq_u32(t389[0], t399[0])]);
									{
										let t401 = splat(1u32);
										let t402: R<1> = R([vaddq_u32(x21[0], t401[0])]);
										x19 = R([vbslq_u32(t400[0], t402[0], x19[0])]);
									}
									let t403: R<1> = R([vbicq_u32(t389[0], t399[0])]);
									{
										x20 = R([vbslq_u32(t403[0], x21[0], x20[0])]);
									}
								}
								let t404 = words1(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t405[j] as usize * 200));
								let t406 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t406[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

