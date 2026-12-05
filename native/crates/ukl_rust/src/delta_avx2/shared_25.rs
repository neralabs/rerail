//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7421571aa58a00dd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t0, x1, x2);
		return res;
	}
	let t1 = i5999b3a43fbc0e31(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t3) {
		let t5 = splat(a1);
		let t6 = ia9ad6512be3a3c9a(l, lid0, t3, x0, t5, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t6[r], t2[r])));
	}
	if any(&t4) {
		let t7 = i883bff4aeaa58933(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `clif_f17_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74395be421973333(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = idf1cb3eb5e3a0c9c(l, lid0, live, x0, &mut (*x1), x2, x3);
	res = i3470b919bfc2d5be(l, lid0, live, x0, &mut (*x1), x2, x3, t0);
	return res;
}

/// `merge_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7441b94d0ffcc31f(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i841aecc0a15585cd(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ia2efd47e0639441b(l, lid0, t18.as_ptr(), x30, x31, shared);
	let t19 = iota(x30);
	let t20 = Z1;
	let t21: R<1> = R([vcneq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmvnq_u32(t21[0])]);
	let mut t23: R<1> = t21;
	if any(&t22) {
		let t24: R<1>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 8];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t18.as_ptr());
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
		} else {
			let t29 = if9cb0dc09e4ef856(l, lid0, t22, t18.as_ptr());
			t24 = splat(if t29 { u32::MAX } else { 0 });
		}
		t23 = R([vbslq_u32(t22[0], t24[0], t23[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t23[0])]);
	}
	if any(&live) {
		let t30 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = ibb398414e703c345(l, lid0, live, t18.as_ptr());
		let t32 = if9ee2fac816f33cf(l, lid0, live, t30, t16.as_ptr(), t31);
		i5aa68ed40014d2ec(l, lid0, live, t16.as_ptr(), t18.as_ptr(), x39, t32.as_ptr(), 2u32, arg5);
		let t33 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t33) {
			let t34 = i326d2c74463e9e67(l, lid0, live, t16.as_ptr(), x39);
			ic9f3724e50142e87(l, lid0, live, x39, t34.as_ptr(), arg5);
		}
		let t35 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t35) {
			let t36 = i326d2c74463e9e67(l, lid0, live, t16.as_ptr(), x39);
			id9d246ba24791eb6(l, lid0, live, t16.as_ptr(), x39, t36.as_ptr(), arg5);
		}
	}
}

/// `wv_xemit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74562e4272be9466(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1: R<1> = R([vandq_u32(t0[0], live[0])]);
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(live, t2);
		let t4 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t3, 256);
		let t5 = ix_on(live, t2);
		let t6 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t5, 256);
		let t7: R<1> = R([vaddq_u32(x5[0], x6[0])]);
		let t8 = ix_on(live, t2);
		let t9 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t8, 256);
		let t10 = iad5df55d7c5124bd(l, lid0, live, t9, x1);
		i69f38b0511cbefe1(l, lid0, live, t4, t6, x4, t7, x3, t10, x2);
	}
	let t11 = splat(1u32);
	res = R([vaddq_u32(x6[0], t11[0])]);
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74700ff58cdf3b2c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i0484dc2ad4c07e0f(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = i1829aaefa0eaeacb(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `consolidate_enc_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7480bf61c0826383(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i970a5148cfafe7aa(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ic3a7852708b8ea4e(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		i3cdec83c7e144a50(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `square_map_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74c453f23da0e8d2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `consolidate_digests_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i750b50e9b2ac4809(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7565f67111ae4a23(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wv_run_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b5b548e609495d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<2>, x5: R<1>, mut x6: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x13, mut x14, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 10];
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = t2 + splat64(360u64);
	x7 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x7[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x8 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 256);
		let t8 = addrs_w(x8, live);
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t15 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t14, t11[j]);
				let t16: u64 = t15 as usize as u64;
				t12[j] = t16 as u32;
				t12[8 + j] = (t16 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t9 = i6e0352c6bf79f6ca(l, lid0, live, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x2);
		}
		x9 = t9;
		let t17 = addrs_w(x9, live);
		let t18 = ix_on(live, t0);
		let t19 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t18, 256);
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i520f3b4e29864296(l, lid0, live, t19, x1);
		}
		x10 = t20;
		let t27 = splat(4294967295u32);
		x11 = t27;
		x12 = 0u32;
		let t28: R<1>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t31 = [0u32; 8];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t30[j]);
				t31[j] = t33;
			}
			t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			t28 = i6014be497089977a(l, lid0, live, x7);
		}
		let t34: R<1> = R([t28[0]]);
		let t35 = x8 + cat_w(t34, Z1);
		x13 = lda_u32(t35, live);
		let mut t36 = live;
		loop {
			let t37 = splat(x12);
			let t38: R<1> = R([vcltq_u32(t37[0], x13[0])]);
			let t39: R<1> = R([vceqq_u32(x11[0], t27[0])]);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			t36 = R([vandq_u32(t36[0], t40[0])]);
			if !any(&t36) { break; }
			let t41: R<1>;
			let t42 = bits(&t36);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], x12, 0u32);
					t45[j] = t47;
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				let t48 = splat(x12);
				t41 = i7eaadaf05cc83777(l, lid0, t36, x8, x7, t48, 0u32);
			}
			let t49: R<1> = R([vceqq_u32(t41[0], x2[0])]);
			let t50: R<1> = R([vandq_u32(t36[0], t49[0])]);
			let mut t51: R<1> = t49;
			if any(&t50) {
				let t52: R<1>;
				let t53 = bits(&t50);
				if t53.count_ones() <= 2 {
					let t54 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t56 = [0u32; 8];
					let mut t57 = t53;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x12, 1u32);
						t56[j] = t58;
					}
					t52 = core::mem::transmute::<[u32; 8], R<1>>(t56);
				} else {
					let t59 = splat(x12);
					t52 = i7eaadaf05cc83777(l, lid0, t50, x8, x7, t59, 1u32);
				}
				let t60: R<1> = R([vceqq_u32(t52[0], x10[0])]);
				t51 = R([vbslq_u32(t50[0], t60[0], t51[0])]);
			}
			let t61: R<1> = R([vandq_u32(t36[0], t51[0])]);
			{
				let t62 = splat(x12);
				x11 = R([vbslq_u32(t61[0], t62[0], x11[0])]);
			}
			let t63: R<1> = R([vandq_u32(t36[0], live[0])]);
			let t64 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t65: R<1> = R([vceqq_u32(x11[0], t27[0])]);
		let t66: R<1> = R([vandq_u32(live[0], t65[0])]);
		{
			res = R([vbslq_u32(t66[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], t66[0])]);
		}
		if any(&live) {
			let t67: R<1> = R([vshlq_u32(x10[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t68: R<1> = R([vorrq_u32(x2[0], t67[0])]);
			let t69 = splat(2654435769u32);
			x14 = R([veorq_u32(t69[0], t68[0])]);
			x15 = 0u32;
			let mut t70 = live;
			loop {
				let t71 = ix_on(t70, t0);
				let t72 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t71, 256);
				let t73: R<1>;
				let t74 = bits(&t70);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t72);
					let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t77 = [0u32; 8];
					let mut t78 = t74;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j]);
						t77[j] = t79;
					}
					t73 = core::mem::transmute::<[u32; 8], R<1>>(t77);
				} else {
					t73 = i6b371e870e33c626(l, lid0, t70, t72, x1);
				}
				let t80 = splat(x15);
				let t81: R<1> = R([vcltq_u32(t80[0], t73[0])]);
				t70 = R([vandq_u32(t70[0], t81[0])]);
				if !any(&t70) { break; }
				let t82: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((x15 & 31) as i32)))]);
				let t83 = splat(1u32);
				let t84: R<1> = R([vandq_u32(t82[0], t83[0])]);
				let t85: R<1> = R([vcneq_u32(t84[0], t4[0])]);
				let t86: R<1> = R([vandq_u32(t70[0], t85[0])]);
				if any(&t86) {
					let t87: R<1>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], x15);
							t90[j] = t92;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
					} else {
						let t93 = splat(x15);
						t87 = i76407ef7fb0397e1(l, lid0, t86, x1, t93);
					}
					let t94 = ieb6bd288526c8513(l, lid0, t86, x0b, x0i, t87);
					let t95: R<1>;
					let t96 = bits(&t86);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(t94);
						let mut t99 = [0u32; 8];
						let mut t100 = t96;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t97[j], ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = t101;
						}
						t95 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						t95 = i6a7b18f3f38f0fb7(l, lid0, t86, x14, t94);
					}
					x14 = R([vbslq_u32(t86[0], t95[0], x14[0])]);
				}
				let t102: R<1> = R([vandq_u32(t70[0], live[0])]);
				let t103 = x15;
				x15 = x15.wrapping_add(1u32);
			}
			let t104: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x14 = R([veorq_u32(x14[0], t104[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
				let mut t108 = [0u32; 8];
				let mut t109 = t106;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8);
					t108[j] = t110;
				}
				t105 = core::mem::transmute::<[u32; 8], R<1>>(t108);
			} else {
				t105 = i6cd760f636978dbc(l, lid0, live, x9);
			}
			let t111 = splat(1u32);
			x16 = R([vsubq_u32(t105[0], t111[0])]);
			let t112: R<1>;
			let t113 = bits(&live);
			if t113.count_ones() <= 2 {
				let t114 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t115 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t117 = [0u32; 8];
				let mut t118 = t113;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
					t117[j] = t119;
				}
				t112 = core::mem::transmute::<[u32; 8], R<1>>(t117);
			} else {
				t112 = i7eaadaf05cc83777(l, lid0, live, x8, x7, x11, 4u32);
			}
			x17 = t112;
			let t120: R<1>;
			let t121 = bits(&live);
			if t121.count_ones() <= 2 {
				let t122 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t125 = [0u32; 8];
				let mut t126 = t121;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j], t124[j], 3u32);
					t125[j] = t127;
				}
				t120 = core::mem::transmute::<[u32; 8], R<1>>(t125);
			} else {
				t120 = i7eaadaf05cc83777(l, lid0, live, x8, x7, x11, 3u32);
			}
			let t128: R<1>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t131 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t132 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t133 = [0u32; 8];
				let mut t134 = t129;
				while t134 != 0 {
					let j = t134.trailing_zeros() as usize;
					t134 &= t134 - 1;
					let t135 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j], 2u32);
					t133[j] = t135;
				}
				t128 = core::mem::transmute::<[u32; 8], R<1>>(t133);
			} else {
				t128 = i7eaadaf05cc83777(l, lid0, live, x8, x7, x11, 2u32);
			}
			let t136: R<1> = R([vsubq_u32(t128[0], t111[0])]);
			let t137: R<1> = R([vandq_u32(x14[0], t136[0])]);
			let t138 = splat(4u32);
			let t139: R<1> = R([vmulq_u32(t138[0], t137[0])]);
			x18 = R([vaddq_u32(t120[0], t139[0])]);
			let t140: R<1> = R([x18[0]]);
			let t141 = x8 + cat_w(t140, Z1);
			x19 = lda_u32(t141, live);
			let mut t142 = live;
			loop {
				let t143: R<1> = R([vcneq_u32(x19[0], t4[0])]);
				t142 = R([vandq_u32(t142[0], t143[0])]);
				if !any(&t142) { break; }
				let mut t144 = Z1;
				x20 = R([vsubq_u32(x19[0], t111[0])]);
				let t145: R<1>;
				let t146 = bits(&t142);
				if t146.count_ones() <= 2 {
					let t147 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
					let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let mut t149 = [0u32; 8];
					let mut t150 = t146;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t147[8 + j] as u64) << 32 | t147[j] as u64) as usize as *const u8, t148[j]);
						t149[j] = t151 as u32;
					}
					t145 = core::mem::transmute::<[u32; 8], R<1>>(t149);
				} else {
					t145 = i1c16358baa90b734(l, lid0, t142, x9, x20);
				}
				let t152 = splat(0i32 as u32);
				let t153: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t145[0]), vreinterpretq_s32_u32(t152[0]))]);
				let t154: R<1> = R([vandq_u32(t142[0], t153[0])]);
				if any(&t154) {
					t144 = R([vorrq_u32(t144[0], t154[0])]);
				}
				let t155: R<1> = R([vbicq_u32(vandq_u32(t142[0], live[0]), t144[0])]);
				if any(&t155) {
					let t156: R<1>;
					let t157 = bits(&t155);
					if t157.count_ones() <= 2 {
						let mut t158 = [0u32; 8];
						let mut t159 = t157;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t161 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), t160);
							t158[j] = if t161 { u32::MAX } else { 0 };
						}
						t156 = core::mem::transmute::<[u32; 8], R<1>>(t158);
					} else {
						t156 = i6c98676ea913e5a0(l, lid0, t155, x0b.wrapping_add(208u64 as usize), x0i);
					}
					let t162: R<1> = R([vandq_u32(t155[0], t156[0])]);
					let mut t163: R<1> = t156;
					if any(&t162) {
						let t164: R<2>;
						let t165 = bits(&t162);
						if t165.count_ones() <= 2 {
							let t166 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
							let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
							let mut t169 = [0u32; 16];
							let mut t170 = t165;
							while t170 != 0 {
								let j = t170.trailing_zeros() as usize;
								t170 &= t170 - 1;
								let t171 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j], t168[j]);
								let t172: u64 = t171 as u64;
								t169[j] = t172 as u32;
								t169[8 + j] = (t172 >> 32) as u32;
							}
							t164 = core::mem::transmute::<[u32; 16], R<2>>(t169);
						} else {
							t164 = ida10d64194e4ab8c(l, lid0, t162, x9, x20, x16);
						}
						let t173 = ix_on(t162, t0);
						let t174 = ld_u32(x0b.wrapping_add(208u64 as usize).wrapping_add(40u64 as usize) as *const u8, t173, 256);
						let t175: R<1> = R([t174[0]]);
						let t176 = ge64s(t164, cat_w(t175, Z1));
						t163 = R([vbslq_u32(t162[0], t176[0], t163[0])]);
					}
					let t177: R<1> = R([vandq_u32(t155[0], t163[0])]);
					if any(&t177) {
						t144 = R([vorrq_u32(t144[0], t177[0])]);
					}
					let t178: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t144[0])]);
					if any(&t178) {
						let t179 = i0f0b4eb3089527f3(l, lid0, t178, x0b, x0i, x1, x9, x20);
						let t180: R<1> = R([vmvnq_u32(t179[0])]);
						let t181: R<1> = R([vandq_u32(t178[0], t180[0])]);
						if any(&t181) {
							t144 = R([vorrq_u32(t144[0], t181[0])]);
						}
						let t182: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t144[0])]);
						if any(&t182) {
							let t183 = splat(2147483648u32);
							let t184: R<1> = R([vorrq_u32(x20[0], t183[0])]);
							let t185: R<1>;
							let t186 = bits(&t182);
							if t186.count_ones() <= 2 {
								let t187 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t188 = core::mem::transmute::<R<1>, [u32; 8]>(t184);
								let t189 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
								let t191 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t192 = [0u32; 8];
								let mut t193 = t186;
								while t193 != 0 {
									let j = t193.trailing_zeros() as usize;
									t193 &= t193 - 1;
									let t194 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
									t192[j] = t194;
								}
								t185 = core::mem::transmute::<[u32; 8], R<1>>(t192);
							} else {
								let t195 = splat(1i32 as u32);
								t185 = i74562e4272be9466(l, lid0, t182, x0b, x0i, x1, t184, t195, x4, x5, x6);
							}
							x6 = R([vbslq_u32(t182[0], t185[0], x6[0])]);
							if x3 {
								res = R([vbslq_u32(t182[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t182[0])]);
							}
						}
					}
				}
				let t196: R<1> = R([vandq_u32(t142[0], live[0])]);
				if any(&t196) {
					let t197: R<1> = R([vsubq_u32(x19[0], t111[0])]);
					let t198: R<1> = R([vmulq_u32(t138[0], t197[0])]);
					let t199: R<1> = R([vaddq_u32(x17[0], t198[0])]);
					let t200: R<1> = R([t199[0]]);
					let t201 = x8 + cat_w(t200, Z1);
					let t202 = lda_u32(t201, t196);
					x19 = R([vbslq_u32(t196[0], t202[0], x19[0])]);
				}
				t142 = R([vandq_u32(t142[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b98f2d17020c08(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vsubq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75c3f153d08aacdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = ibd97e34dbff8a734(l, lid0, live, x0, x1, x2, x3);
	let t0 = i4bb65e38f4504c28(l, lid0, live, x0, x1, x2, x3);
	let t1 = ::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x4)).0;
	res = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())).0;
	return res;
}

/// `ukl_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75e679689e8c1031(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(x1);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(x1);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], x0[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `k0_pass_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i760530b12395fe95(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i6874341529fc457a(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76104f6044fb612f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
		x3 = R([vbslq_u32(t7[0], t9[0], x3[0])]);
		x4 = R([vbslq_u32(t7[0], x3[0], x4[0])]);
		let mut t10 = t7;
		loop {
			let t11: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t12 = ix_on(t10, x4);
			let t13 = ld_u8(a1 as *const u8, t12, 1);
			let t14 = splat(125i32 as u32);
			let t15: R<1> = R([vcneq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t11[0], t15[0])]);
			t10 = R([vandq_u32(t10[0], t16[0])]);
			if !any(&t10) { break; }
			let t17 = bits(&t10);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < a0;
						if t20 {
							t20 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words1(x4);
					t22[j] = x4_j as u32;
					x4 = regs1(t22);
				}
				break;
			}
			let t23: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t24 = x4;
			x4 = R([vsubq_u32(x4[0], t23[0])]);
		}
		let t25: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(t7[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(t7[0], t25[0])]);
		{
			let t29: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		{
			t26 = R([vbslq_u32(t28[0], x4[0], t26[0])]);
		}
		x5 = R([vbslq_u32(t7[0], t26[0], x5[0])]);
	}
	let t30: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t30) {
		x3 = R([vbslq_u32(t30[0], x2[0], x3[0])]);
		let t31: R<1>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i46bc823a217b297b(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = i9ceaed5414d43d49(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t30[0], t31[0], x5[0])]);
		x4 = R([vbslq_u32(t30[0], t31[0], x4[0])]);
		let t38 = splat(4294967295u32);
		let t39: R<1> = R([vceqq_u32(x4[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
		{
			res = R([vbslq_u32(t40[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
	}
	if any(&live) {
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i44b6451f94dd9343(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t49 = splat(4294967295u32);
		let t50: R<1> = R([vceqq_u32(x6[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			res = R([vbslq_u32(t51[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53: R<1> = R([vcgeq_u32(x6[0], t52[0])]);
			let t54 = splat(56320u32);
			let t55: R<1> = R([vcltq_u32(x6[0], t54[0])]);
			let t56: R<1> = R([vandq_u32(t53[0], t55[0])]);
			let t57 = splat(1u32);
			let t58: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t59: R<1> = R([vcltq_u32(t58[0], t0[0])]);
			let t60: R<1> = R([vandq_u32(t56[0], t59[0])]);
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64: R<1> = R([vceqq_u32(t62[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t60[0], t64[0])]);
			let t66: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vandq_u32(t65[0], t70[0])]);
			let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t72) {
				let t73 = splat(2u32);
				let t74: R<1> = R([vaddq_u32(x5[0], t73[0])]);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i46bc823a217b297b(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = i9ceaed5414d43d49(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82: R<1> = R([vceqq_u32(x7[0], t49[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t72[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t72[0], t82[0])]);
				{
					t83 = R([vbslq_u32(t84[0], t49[0], t83[0])]);
				}
				if any(&t85) {
					let t86: R<1> = R([vaddq_u32(x5[0], t73[0])]);
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t86);
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i44b6451f94dd9343(l, lid0, t85, t94, t86, x7);
					}
					t83 = R([vbslq_u32(t85[0], t87[0], t83[0])]);
				}
				x8 = t83;
				let t95: R<1> = R([vcgeq_u32(x8[0], t54[0])]);
				let t96 = splat(57344u32);
				let t97: R<1> = R([vcltq_u32(x8[0], t96[0])]);
				let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t72[0], t98[0])]);
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t100: R<1> = R([vsubq_u32(x6[0], t52[0])]);
					let t101: R<1> = R([vshlq_u32(t100[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t102 = splat(65536u32);
					let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
					let t104: R<1> = R([vsubq_u32(x8[0], t54[0])]);
					let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
					res = R([vbslq_u32(t99[0], t105[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
			}
			if any(&live) {
				let t106: R<1>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
				} else {
					t106 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(live[0], t106[0])]);
				let t114: R<1> = R([vbicq_u32(live[0], t106[0])]);
				{
					t112 = R([vbslq_u32(t113[0], x6[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], t49[0], t112[0])]);
				}
				res = R([vbslq_u32(live[0], t112[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `house_word`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i762bee3b00dd7ed0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (40u32) == 8u32 && ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
			let t5 = (40u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `ix_ordered`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i762c3d951776a804(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i7bd9da8edf13e8ee(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z1;
	res = R([vcneq_u32(t4[0], t5[0])]);
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76407ef7fb0397e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	res = R([vaddq_u32(x0[0], t4[0])]);
	return res;
}

/// `ch_pattern_insert`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i764692aa7deb6730(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ie46e91091797adb7(l, lid0, live, x3, x4);
	x5 = t0 & x2.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x6 = x1.wrapping_add(8u32.wrapping_mul(x5));
		x7 = (x0.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned();
		x8 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			(x0.wrapping_add((x6 as u64) as usize) as *mut u32).write_unaligned(x3);
			(x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x4);
			res = 1i32 != 0;
			return res;
		}
		let mut t2: bool = x7 == x3;
		if t2 {
			t2 = x8 == x4;
		}
		if t2 {
			res = 0i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(1u32) & x2.wrapping_sub(1u32);
	}
	res
}

/// `clif_f17_group`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i766c683189b45e5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = (x3 as u64).wrapping_mul((x1.wrapping_add((44u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shr(35u64 as u32) as u32;
	x5 = (x1.wrapping_add((20u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x4.wrapping_mul(64u32));
	res = (x5 as u64).wrapping_shl(32u64 as u32) | (x3.wrapping_sub(x4.wrapping_mul((x1.wrapping_add((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) as u64);
	return res;
}

/// `delta_key_next_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76770aa9d4fe605b(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i6d83eb77cf3ec40b(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `perm_span`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76916c19f6a6947e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> [[u8; 8]; 8] {
	let [mut x4, mut x5_0, mut x5_4] = [Z1; 3];
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i5383e6322176828e(l, lid0, live, x2, x1);
	let t2 = Z1;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = i2e9b44fd035b876b(l, lid0, live, x2);
	let t4: R<1> = R([vcltq_u32(x4[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			t7 = i2cab3e7538638aa3(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = R([vbslq_u32(t5[0], t15[0], t6[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t17: R<2>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[8 + j] = (t24 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 16], R<2>>(t21);
		} else {
			t17 = i2cab3e7538638aa3(l, lid0, t16, x3, x4);
		}
		let t25: R<1> = R([t17[0]]);
		x5_0 = R([vbslq_u32(t16[0], t25[0], x5_0[0])]);
		let t26 = splat(1u32);
		let t27: R<1> = R([vaddq_u32(x4[0], t26[0])]);
		let t28: R<2>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[8 + j] = (t35 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<2>>(t32);
		} else {
			t28 = i2cab3e7538638aa3(l, lid0, t16, x3, t27);
		}
		let t36: R<1> = R([t28[0]]);
		x5_4 = R([vbslq_u32(t16[0], t36[0], x5_4[0])]);
	}
	let mut t37 = [[0u8; 8]; 8];
	let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x5_0);
	let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x5_4);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a13cc84f2dae8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `clif_f17_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a79bcc63c89a48(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc0ee0da136267b(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(x3.wrapping_add(1u32));
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `same_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77133e87be4a26a2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<1> = R([t3[0]]);
		let t5 = splat(15u32);
		x6 = R([vandq_u32(t4[0], t5[0])]);
		let t6 = i12ca8f55fff2aaab(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = i12ca8f55fff2aaab(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7723df939e248b70(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i970a5148cfafe7aa(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ieca28be3e006d6f7(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t22 = splat(8u32);
		let t23: R<1> = R([vaddq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vcltq_u32(t1[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = i1a7a301175d88fff(l, lid0, t25, t12.as_ptr() as *const u8, 0u32, x35);
			let t27 = bits(&t25);
			if t27.count_ones() <= 2 {
				let mut t28 = t27;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t30: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(280));
					if06b8ef10f4b7d90(l, lid0, x35, t29, t30, x32.wrapping_add(j as u32));
				}
			} else {
				i6e6fe8bab884f28e(l, lid0, t25, x35, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x32);
			}
		}
		let t31 = i3ebb15387aaaf876(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t32 = ix_on(live, t14);
		let t33 = ld_u32((t31.as_ptr() as *const u8) as *const u8, t32, 216);
		let t34 = i3ebb15387aaaf876(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t35 = ix_on(live, t14);
		let t36 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t35, 216);
		let t37: R<1> = R([vaddq_u32(t33[0], t36[0])]);
		let t38 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39: R<1> = R([vmulq_u32(t37[0], t38[0])]);
		let t40: R<1> = R([vcltq_u32(t1[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
		if any(&t41) {
			let t42 = i5d29cd83865be9c0(l, lid0, t41, t12.as_ptr() as *const u8, 0u32, x35);
			let t43 = ix_on(t41, t14);
			let t44 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t43, 64);
			let t45 = ix_on(t41, t14);
			let t46 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t45, 104);
			let t47 = ix_on(t41, t14);
			let t48 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t47, 104);
			let t49: R<1>;
			let t50 = bits(&t41);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
				let mut t54 = [0u32; 8];
				let mut t55 = t50;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, 32u32, t52[j], t53[j]);
					t54[j] = t56;
				}
				t49 = core::mem::transmute::<[u32; 8], R<1>>(t54);
			} else {
				t49 = i869658fcd4733343(l, lid0, t41, t44, 32u32, t46, t48);
			}
			i695c2f629b36adbf(l, lid0, t41, x35, t20.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, t49, x32);
		}
	}
}

/// `wave_source_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7730802642a8cf21(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = idaeb36ce825586b0(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 1u32);
		let t13 = splat(4294967295u32);
		let t14: R<1> = R([vceqq_u32(x35[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i556270d6317fc0ac(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z1;
			x37 = ie2bcc577c6cb018a(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 1u32, t23, t24);
			let t25 = splat(268435456u32);
			let t26: R<1> = R([vorrq_u32(t25[0], x37[0])]);
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i5eb6b67aede8ef98(l, lid0, live, t27, t1, t28);
			let t30 = words1(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777ecc1d705170eb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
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
	let t2 = if52821fa14d93fed(l, lid0, live, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = id5e4e0e3cb682874(l, lid0, splat(u32::MAX), a2, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = i90464d04b878c936(l, lid0, t3, t1, x2);
		}
		let t11 = splat(0i32 as u32);
		let t12: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t5[0]), vreinterpretq_s32_u32(t11[0]))]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `kill_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a8abf871356497(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

