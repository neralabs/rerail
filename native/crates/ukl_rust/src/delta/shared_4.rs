//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_rowsout_inner`.
pub(super) unsafe fn i0cef7f894f884beb(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = clt_r(t1, t21);
		let t23 = live & t22;
		if any(&t23) {
			i89840fdd17db4c9b(l, lid0, t23, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
			i6a60246e55c6eeca(l, lid0, t23, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
		}
		let t24 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t25, 216);
		let t27 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32((t27.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t28, 216);
		let t30 = t26 + t29;
		let t31 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t32 = t30 * t31;
		let t33 = clt_r(t1, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = i3bbe83a530e7703e(l, lid0, t34, t12.as_ptr() as *const u8, 0u32, x35);
			i22fa190bc174f6f8(l, lid0, t34, x35, t20.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x32);
		}
		let t36 = ix_on(live, t14);
		let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t36, 208);
		let t38 = ie97465fd132fcc5e(l, lid0, live, t37);
		let t39 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = i33aa8659a4d99d71(l, lid0, live, t39);
		let t41 = t38 * t40;
		let t42 = clt_r(t1, t41);
		let t43 = live & t42;
		if any(&t43) {
			let t44 = i3bbe83a530e7703e(l, lid0, t43, t12.as_ptr() as *const u8, 0u32, x35);
			let t45 = bits(&t43);
			if t45.count_ones() <= 2 {
				let mut t46 = t45;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208));
					let t48: *const u8 = ((t44.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(472));
					ib56377f40ef8da28(l, lid0, t47, x35, t48, x32.wrapping_add(j as u32));
				}
			} else {
				i9eb4a1a37772c738(l, lid0, t43, t12.as_ptr() as *const u8, 0u32, x35, t44.as_ptr() as *const u8, 0u32, x32);
			}
		}
	}
}

/// `wave_gate_lowest_inner`.
pub(super) unsafe fn i0d0ab1ba5cd32d24(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
		} else {
			let mut t14 = Z2;
			if ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t16 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x33 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19 = splat(1u32);
		let t20 = ceq_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t21) {
				let t23 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t22 = R(core::array::from_fn(|r| vld1q_u32((t23 as *const u32).add(4 * r))));
			} else {
				let mut t24 = Z2;
				if ((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t21) {
					let t25 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t26 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t24 = ldj_u32(|j| t25.add(j * t26) as *const u8);
				} else {
					let t27: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t28 = ix_on(t21, t27);
					t24 = ld_u32(x33 as *const u8, t28, 1);
				}
				t22 = t24;
			}
			let t29 = splat(4294967295u32);
			let t30 = t29 - t22;
			let t31 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(t21)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x33.wrapping_add(372usize) as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t30)))));
		}
	}
}

/// `clif_f17_side`.
#[inline(never)]
pub(super) unsafe fn i0d67d11bdd74819b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32, x4: R<2>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((24u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(8u32.wrapping_mul(x3));
	x5 = t1 + t2;
	let t3 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x6 = lo(t3);
	let t4 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x7 = lo(t4);
	x8 = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32(-10))));
	let t5 = splat(4u32);
	let t6 = t5 * x8;
	let t7 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t6)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x9 = lo(t7);
	let t8 = t5 * x8;
	let t9 = t8 + t5;
	let t10 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t9)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x10 = lo(t10);
	x11 = x10;
	let mut t11 = live;
	loop {
		let t12 = clt_r(x9, x10);
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13 = x9 + x10;
		x12 = R(core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t14 = splat(8u32);
		let t15 = t14 * x12;
		let t16 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t11)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t15)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t17: R<2> = lo(t16);
		let t18 = clt_r(t17, x4);
		let t19 = t11 & t18;
		{
			let t20 = splat(1u32);
			let t21 = x12 + t20;
			x9 = bsl_r(t19, t21, x9);
		}
		let t22 = t11 & !t18;
		{
			x10 = bsl_r(t22, x12, x10);
		}
	}
	let t23 = clt_r(x9, x11);
	let t24 = live & t23;
	let mut t25: R<2> = t23;
	if any(&t24) {
		let t26 = splat(8u32);
		let t27 = t26 * x9;
		let t28 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t24)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t29: R<2> = lo(t28);
		let t30 = ceq_r(t29, x4);
		t25 = bsl_r(t24, t30, t25);
	}
	let t31 = live & t25;
	if any(&t31) {
		let t32 = splat(8u32);
		let t33 = t32 * x9;
		let t34 = t33 + t5;
		let t35 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t31)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t34)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t36: R<2> = lo(t35);
		res = bsl_r(t31, t36, res);
		live = live & !t31;
	}
	if any(&live) {
		let t37 = Z2;
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `wv_px_first`.
pub(super) unsafe fn i0d6a1372de3724cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = id0261111f972eda2(l, lid0, splat(u32::MAX), x0, 520u32, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = id0261111f972eda2(l, lid0, t0, x0, 520u32, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i3235ebf0dfd9f4aa(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = ic2b53ac4928f2e10(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = ceq_r(t24, x5);
			let t30 = t18 & t29;
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t18 & live;
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t34 = t0 & live;
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `ch_loc_col`.
#[inline]
pub(super) unsafe fn i0e1cf35503f2806a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `wv_settled`.
pub(super) unsafe fn i0e289582c36cbcee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			let t4 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = splat64(x0 as usize as u64);
	x5 = iac98e9ce7091c25a(l, lid0, live, t7, t0, 4u32);
	let t8: R<2>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t9 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
		t8 = R(core::array::from_fn(|r| vld1q_u32((t9 as *const u32).add(4 * r))));
	} else {
		let mut t10 = Z2;
		if ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t11 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			let t12 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t10 = ldj_u32(|j| t11.add(j * t12) as *const u8);
		} else {
			let t13: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t14 = ix_on(live, t13);
			t10 = ld_u32(x1 as *const u8, t14, 1);
		}
		t8 = t10;
	}
	x6 = t8;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x5, t15);
	let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-3))));
	let t18 = splat(x3);
	let t19 = cne_r(t17, t18);
	let t20 = t16 | t19;
	let t21 = live & t20;
	{
		res = bsl_r(t21, t15, res);
		live = live & !t21;
	}
	if any(&live) {
		let t22: R<2>;
		if ((x4) == (4u32)) {
			let t23 = splat(5u32);
			let t24 = ceq_r(x6, t23);
			let t25 = splat(6u32);
			let t26 = ceq_r(x6, t25);
			let t27 = t24 | t26;
			t22 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t27[r])));
		} else {
			let t28 = Z2;
			let t29 = ceq_r(x6, t28);
			let t30: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x4 == 3u32 { u32::MAX } else { 0 }), t29[r])));
			let t31: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(4 * r))));
			} else {
				let mut t33 = Z2;
				if ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x1 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			let t38 = ceq_r(t31, t28);
			let t39 = t30 & t38;
			t22 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r])));
		}
		x7 = tst_r(t22, t22);
		let mut t40 = Z2;
		let t41 = live & x7;
		let t42 = live & !x7;
		{
			let t43: R<2> = R(core::array::from_fn(|r| vandq_u32(x5[r], vdupq_n_u32(7u32))));
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, t15, t40);
		}
		res = bsl_r(live, t40, res);
		live = live & !live;
	}
	res
}

/// `k0_nodes`.
#[inline]
pub(super) unsafe fn i0e2a4e2fc3b6ec5a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `merge_place_items_inner`.
pub(super) unsafe fn i0e3835476300cc71(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i9d2aabe21dcfac72(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9d2aabe21dcfac72(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `wave_head_write_inner`.
pub(super) unsafe fn i0e6a0ab3b0732ba9(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x60 = [[0u8; 128]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x47: u32 = 0;
	let mut x53: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x64: u32 = 0;
	let [mut x39, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x49, mut x54, mut x58, mut x59, mut x62, mut x65] = [Z2; 13];
	let [mut x50, mut x51, mut x52, mut x55, mut x61, mut x63] = [Z4; 6];
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x37 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i3440cf059c1b5924(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x39 = ld_u32(x37 as *const u8, t15, 1);
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x39[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t17 = splat(6u32);
		let t18 = cne_r(t16, t17);
		let t19 = live & t18;
		{
			live = live & !t19;
		}
		if any(&live) {
			x40 = (arg2 as *const u32).read_unaligned();
			x41 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x42 = i9765651bace89b26(l, lid0, live, x33, x36, x37, t1, x40);
			x43 = ibcc45655ab04841c(l, lid0, live, x33, x36, x37, t1, x40, x41);
			let t20 = ieff45cb2eb5b3c2b(l, lid0, live, x43);
			let t21 = !t20;
			let t22 = live & t21;
			{
				live = live & !t22;
			}
			if any(&live) {
				let t23 = splat64(x37 as usize as u64);
				let t24 = Z2;
				let t25 = i3440cf059c1b5924(l, lid0, live, t23, t1, t24);
				let t26 = ix_on(live, t25);
				let t27 = ld_u32(x37 as *const u8, t26, 1);
				let t28 = splat64(x33 as usize as u64);
				let t29 = splat(x40);
				x44 = i5ad524bd31389b49(l, lid0, live, t28, t27, t29);
				let t30 = splat(268435455u32);
				x45 = x39 & t30;
				let t31 = splat64(x33 as usize as u64);
				x46 = icbe997ebadc373c4(l, lid0, live, t31, x44);
				let t32 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = i3155d5f1660c1e67(l, lid0, live, arg1, t32, t33, 5u32, x41, 2u32);
				let t35 = splat(x41.wrapping_mul(8u32));
				let t36 = t35 + x43;
				let t37 = splat64(x36 as usize as u64);
				x48 = i8012ae76150c141c(l, lid0, live, t37, t36);
				let t38 = ieb6d55c18f642f8f(l, lid0, live, x33, x36, x37, t1, x40);
				let t39 = splat(4294967295u32);
				let t40 = cne_r(t38, t39);
				let t41 = live & t40;
				if any(&t41) {
					x49 = i58520ee34b0a5155(l, lid0, t41, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x38, x32, x40, x41);
					let t42 = ceq_r(x49, t39);
					let t43 = t41 & t42;
					{
						live = live & !t43;
					}
					let t44 = t41 & live;
					if any(&t44) {
						let t45 = splat(4u32);
						let t46 = t45 * x49;
						let t47 = splat(2u32);
						let t48 = t46 + t47;
						let t49 = t45 * t48;
						let t50 = splat(384u32);
						let t51 = t50 + t49;
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x38 as *const u8, t52, 1);
						x50 = cat_w(lo(t53), Z2);
						let t54 = t45 * x49;
						let t55 = splat(1u32);
						let t56 = t54 + t55;
						let t57 = t45 * t56;
						let t58 = t50 + t57;
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x38 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x51 = x50 + t61;
						let t62 = cne_r(x45, t30);
						let t63 = splat(268435454u32);
						let t64 = cne_r(x45, t63);
						let t65 = t62 & t64;
						let t66 = t44 & t65;
						if any(&t66) {
							let t67 = splat(5u32);
							let t68 = t67 + x43;
							let t69 = ix_on(t66, t68);
							let t70 = arg1 as *const u32;
							let mut t71 = Z2;
							let t72 = words2(t69);
							t71 = ldj_u32(|j| t70.add(t72[j] as usize) as *const u8);
							let t73: R<4>;
							let t74 = bits(&t66);
							if t74.count_ones() <= 2 {
								let t75 = words2(t71);
								let mut t76 = [0u32; 16];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t73 = regs4(t76);
							} else {
								t73 = i81357dfff88ca4fe(l, lid0, t66, t0.as_ptr(), t71);
							}
							x52 = t73;
							let t80 = addrs_w(x52, t66);
							x53 = 0u32;
							let mut t81 = t66;
							loop {
								let t82 = splat(x53);
								let t83 = clt_r(t82, x46);
								t81 = t81 & t83;
								if !any(&t81) { break; }
								let t84 = i0961616a02e150d0(l, lid0, t81, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x53);
								let t85 = bits(&t81);
								if t85.count_ones() <= 2 {
									let t86 = words4(x52);
									let t87 = words2(x45);
									let t88 = words4(t84);
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], x53, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as i64);
									}
								} else {
									let t90 = splat(x53);
									i7c9459bd73b0d288(l, lid0, t81, x52, x45, t90, t84);
								}
								let t91 = t81 & live;
								let t92 = x53;
								x53 = x53.wrapping_add(1u32);
							}
							let t93 = t66 & x48;
							if any(&t93) {
								let t94 = ic2ee795d7844de37(l, lid0, t93, t0.as_ptr(), x33, x36, t34.as_ptr(), x37, x32);
								let t95 = bits(&t93);
								if t95.count_ones() <= 2 {
									let t96 = words4(x52);
									let t97 = words2(x45);
									let t98 = words2(x46);
									let t99 = words4(t94);
									let mut t100 = t95;
									while t100 != 0 {
										let j = t100.trailing_zeros() as usize;
										t100 &= t100 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j], t98[j], ((t99[8 + j] as u64) << 32 | t99[j] as u64) as i64);
									}
								} else {
									i7c9459bd73b0d288(l, lid0, t93, x52, x45, x46, t94);
								}
							}
							let t101 = eq64(x50, splat64(0i64 as u64));
							let mut t102 = Z2;
							let t103 = t66 & t101;
							let t104 = t66 & !t101;
							{
								let t105 = splat(1i32 as u32);
								t102 = bsl_r(t103, t105, t102);
							}
							{
								let t106 = splat((-1i32) as u32);
								t102 = bsl_r(t104, t106, t102);
							}
							ifdeb45ecfaea103e(l, lid0, t66, x52, x45, t102);
						}
						let t107 = t45 * x49;
						let t108 = t107 + t13;
						let t109 = t45 * t108;
						let t110 = t50 + t109;
						let t111 = ix_on(t44, t110);
						x54 = ld_u32(x38 as *const u8, t111, 1);
						let t112 = eq64(x50, x51);
						let t113 = ceq_r(x54, t30);
						let t114 = t112 | t113;
						let t115 = t44 & t114;
						{
							live = live & !t115;
						}
						let t116 = t44 & live;
						if any(&t116) {
							let t117: R<2>;
							let t118 = bits(&t116);
							if t118.count_ones() <= 2 {
								let mut t119 = [0u32; 8];
								let mut t120 = t118;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									let t121 = i4f1824996f726e50(l, lid0, splat(u32::MAX), x33, x36, x37, x32.wrapping_add(j as u32), x40);
									t119[j] = vgetq_lane_u32::<0>(t121[0]);
								}
								t117 = regs2(t119);
							} else {
								t117 = ib7881df4cd8d09fc(l, lid0, t116, x33, x36, x37, x32, x40);
							}
							let t122 = splat(5u32);
							let t123 = t122 + t117;
							let t124 = ix_on(t116, t123);
							let t125 = arg1 as *const u32;
							let mut t126 = Z2;
							let t127 = words2(t124);
							t126 = ldj_u32(|j| t125.add(t127[j] as usize) as *const u8);
							let t128: R<4>;
							let t129 = bits(&t116);
							if t129.count_ones() <= 2 {
								let t130 = words2(t126);
								let mut t131 = [0u32; 16];
								let mut t132 = t129;
								while t132 != 0 {
									let j = t132.trailing_zeros() as usize;
									t132 &= t132 - 1;
									let t133 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t130[j]);
									let t134: u64 = t133 as usize as u64;
									t131[j] = t134 as u32;
									t131[8 + j] = (t134 >> 32) as u32;
								}
								t128 = regs4(t131);
							} else {
								t128 = i81357dfff88ca4fe(l, lid0, t116, t0.as_ptr(), t126);
							}
							x55 = t128;
							let t135 = addrs_w(x55, t116);
							let t136 = lt64s(splat64(0i64 as u64), x50);
							let t137 = t116 & t136;
							if any(&t137) {
								x56 = 0u32;
								let mut t138 = t137;
								loop {
									let t139 = splat(x56);
									let t140 = clt_r(t139, x46);
									t138 = t138 & t140;
									if !any(&t138) { break; }
									let t141 = i0961616a02e150d0(l, lid0, t138, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x56);
									let t142 = bits(&t138);
									if t142.count_ones() <= 2 {
										let t143 = words4(x55);
										let t144 = words2(x54);
										let t145 = words4(t141);
										let mut t146 = t142;
										while t146 != 0 {
											let j = t146.trailing_zeros() as usize;
											t146 &= t146 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j], x56, ((t145[8 + j] as u64) << 32 | t145[j] as u64) as i64);
										}
									} else {
										let t147 = splat(x56);
										i7c9459bd73b0d288(l, lid0, t138, x55, x54, t147, t141);
									}
									let t148 = t138 & live;
									let t149 = x56;
									x56 = x56.wrapping_add(1u32);
								}
								let t150 = bits(&t137);
								if t150.count_ones() <= 2 {
									let t151 = words4(x55);
									let t152 = words2(x54);
									let t153 = words2(x46);
									let t154 = words4(x50);
									let mut t155 = t150;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8, t152[j], t153[j], ((t154[8 + j] as u64) << 32 | t154[j] as u64) as i64);
									}
								} else {
									i7c9459bd73b0d288(l, lid0, t137, x55, x54, x46, x50);
								}
								let t156 = splat((-1i32) as u32);
								ifdeb45ecfaea103e(l, lid0, t137, x55, x54, t156);
								let t157 = x54;
								x54 = x54 - t137;
							}
							let t158 = lt64s(splat64(0i64 as u64), x51);
							let t159 = t116 & t158;
							if any(&t159) {
								x57 = 0u32;
								let mut t160 = t159;
								loop {
									let t161 = splat(x57);
									let t162 = clt_r(t161, x46);
									t160 = t160 & t162;
									if !any(&t160) { break; }
									let t163 = i0961616a02e150d0(l, lid0, t160, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x57);
									let t164 = bits(&t160);
									if t164.count_ones() <= 2 {
										let t165 = words4(x55);
										let t166 = words2(x54);
										let t167 = words4(t163);
										let mut t168 = t164;
										while t168 != 0 {
											let j = t168.trailing_zeros() as usize;
											t168 &= t168 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j], x57, ((t167[8 + j] as u64) << 32 | t167[j] as u64) as i64);
										}
									} else {
										let t169 = splat(x57);
										i7c9459bd73b0d288(l, lid0, t160, x55, x54, t169, t163);
									}
									let t170 = t160 & live;
									let t171 = x57;
									x57 = x57.wrapping_add(1u32);
								}
								let t172 = bits(&t159);
								if t172.count_ones() <= 2 {
									let t173 = words4(x55);
									let t174 = words2(x54);
									let t175 = words2(x46);
									let t176 = words4(x51);
									let mut t177 = t172;
									while t177 != 0 {
										let j = t177.trailing_zeros() as usize;
										t177 &= t177 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t173[8 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], t175[j], ((t176[8 + j] as u64) << 32 | t176[j] as u64) as i64);
									}
								} else {
									i7c9459bd73b0d288(l, lid0, t159, x55, x54, x46, x51);
								}
								let t178 = splat(1i32 as u32);
								ifdeb45ecfaea103e(l, lid0, t159, x55, x54, t178);
							}
							live = live & !t116;
						}
					}
				}
				if any(&live) {
					let t179 = ceq_r(x45, t30);
					let t180 = live & t179;
					{
						live = live & !t180;
					}
					if any(&live) {
						let t181 = splat64(x37 as usize as u64);
						let t182 = splat(2u32);
						let t183 = i3440cf059c1b5924(l, lid0, live, t181, t1, t182);
						let t184 = ix_on(live, t183);
						x58 = ld_u32(x37 as *const u8, t184, 1);
						let t185 = splat(if (t34.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x59 = x48 & t185;
						let t186 = live & x59;
						if any(&t186) {
							let t187 = i97327448df67dd98(l, lid0, t186, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x60.as_mut_ptr() as *const u8, 0u32);
						}
						let t188 = splat(0i32 as u32);
						let t189: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x58[r]), vreinterpretq_s32_u32(t188[r]))));
						let t190 = live & t189;
						if any(&t190) {
							let t191: R<4>;
							let t192 = bits(&t190);
							if t192.count_ones() <= 2 {
								let mut t193 = [0u32; 16];
								let mut t194 = t192;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t196: u64 = t195 as usize as u64;
									t193[j] = t196 as u32;
									t193[8 + j] = (t196 >> 32) as u32;
								}
								t191 = regs4(t193);
							} else {
								let t197 = if229e26828adcf7e(l, lid0, t190, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t191 = splat64(t197 as usize as u64);
							}
							x61 = t191;
							let t198 = addrs_w(x61, t190);
							x62 = i2fe6d6e82d0ca6d7(l, lid0, t190, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x32, x44, x42);
							let t199 = splat(8u32);
							let t200 = t199 * x45;
							let t201 = t200 + t24;
							let t202 = splat(4u32);
							let t203 = t202 * t201;
							let t204 = splat(448u32);
							let t205 = t204 + t203;
							let t206: R<2> = lo(t205);
							let t207 = x61 + cat_w(t206, Z2);
							sta_u32(t207, t190, x42);
							let t208 = t199 * x45;
							let t209 = splat(1u32);
							let t210 = t208 + t209;
							let t211 = t202 * t210;
							let t212 = t204 + t211;
							let t213: R<2> = lo(t212);
							let t214 = x61 + cat_w(t213, Z2);
							sta_u32(t214, t190, x62);
							let t215 = t199 * x45;
							let t216 = t215 + t182;
							let t217 = t202 * t216;
							let t218 = t204 + t217;
							let t219: R<2> = lo(t218);
							let t220 = x61 + cat_w(t219, Z2);
							sta_u32(t220, t190, t24);
							let t221 = t199 * x45;
							let t222 = t221 + t13;
							let t223 = t202 * t222;
							let t224 = t204 + t223;
							let t225: R<2> = lo(t224);
							let t226 = x61 + cat_w(t225, Z2);
							sta_u32(t226, t190, t30);
							let mut t227 = Z2;
							let t228 = t190 & x59;
							let t229 = t190 & !x59;
							if any(&t228) {
								let t230: R<2>;
								let t231 = bits(&t228);
								if t231.count_ones() <= 2 {
									let t232 = words2(x42);
									let mut t233 = [0u32; 8];
									let mut t234 = t231;
									while t234 != 0 {
										let j = t234.trailing_zeros() as usize;
										t234 &= t234 - 1;
										let t235 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x36, t232[j], 2u32);
										t233[j] = t235;
									}
									t230 = regs2(t233);
								} else {
									let t236 = splat64(x36 as usize as u64);
									t230 = iac98e9ce7091c25a(l, lid0, t228, t236, x42, 2u32);
								}
								let t237: R<2>;
								let t238 = bits(&t228);
								if t238.count_ones() <= 2 {
									let t239 = words2(x42);
									let mut t240 = [0u32; 8];
									let mut t241 = t238;
									while t241 != 0 {
										let j = t241.trailing_zeros() as usize;
										t241 &= t241 - 1;
										let t242 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x36, t239[j], 1u32);
										t240[j] = t242;
									}
									t237 = regs2(t240);
								} else {
									let t243 = splat64(x36 as usize as u64);
									t237 = iac98e9ce7091c25a(l, lid0, t228, t243, x42, 1u32);
								}
								let t244 = t237 - t209;
								let t245 = i2b13f9cbe198b186(l, lid0, t228, t0.as_ptr(), t230, x62, t244);
								let t246: R<2> = lo(t245);
								t227 = bsl_r(t228, t246, t227);
							}
							{
								t227 = bsl_r(t229, t24, t227);
							}
							let t247 = t199 * x45;
							let t248 = t247 + t202;
							let t249 = t202 * t248;
							let t250 = t204 + t249;
							let t251: R<2> = lo(t250);
							let t252 = x61 + cat_w(t251, Z2);
							sta_u32(t252, t190, t227);
							let mut t253 = Z2;
							let t254 = t190 & x59;
							let t255 = t190 & !x59;
							{
								t253 = bsl_r(t254, t209, t253);
							}
							{
								t253 = bsl_r(t255, t24, t253);
							}
							let t256 = t199 * x45;
							let t257 = splat(5u32);
							let t258 = t256 + t257;
							let t259 = t202 * t258;
							let t260 = t204 + t259;
							let t261: R<2> = lo(t260);
							let t262 = x61 + cat_w(t261, Z2);
							sta_u32(t262, t190, t253);
							let t263 = t199 * x45;
							let t264 = t263 + t17;
							let t265 = t202 * t264;
							let t266 = t204 + t265;
							let t267: R<2> = lo(t266);
							let t268 = x61 + cat_w(t267, Z2);
							sta_u32(t268, t190, t24);
							let t269 = t199 * x45;
							let t270 = splat(7u32);
							let t271 = t269 + t270;
							let t272 = t202 * t271;
							let t273 = t204 + t272;
							let t274: R<2> = lo(t273);
							let t275 = x61 + cat_w(t274, Z2);
							sta_u32(t275, t190, t24);
							let t276 = t190 & x59;
							if any(&t276) {
								let t277: R<4>;
								let t278 = bits(&t276);
								if t278.count_ones() <= 2 {
									let mut t279 = [0u32; 16];
									let mut t280 = t278;
									while t280 != 0 {
										let j = t280.trailing_zeros() as usize;
										t280 &= t280 - 1;
										let t281 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t282: u64 = t281 as usize as u64;
										t279[j] = t282 as u32;
										t279[8 + j] = (t282 >> 32) as u32;
									}
									t277 = regs4(t279);
								} else {
									let t283 = if229e26828adcf7e(l, lid0, t276, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t277 = splat64(t283 as usize as u64);
								}
								let t284: R<2> = R(core::array::from_fn(|r| vshlq_u32(x43[r], vdupq_n_s32((28u32 & 31) as i32))));
								let t285 = splat(2147483648u32);
								let t286 = t285 | t284;
								let t287 = x45 + t209;
								let t288 = t286 | t287;
								let t289 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								i8a183bad912eee43(l, lid0, t276, t0.as_ptr(), x36, t34.as_ptr(), t277, x43, x60.as_mut_ptr() as *const u8, 0u32, x46, t289, t288);
							}
							live = live & !t190;
						}
						if any(&live) {
							let t290 = splat(5u32);
							let t291 = t290 + x43;
							let t292 = ix_on(live, t291);
							let t293 = arg1 as *const u32;
							let mut t294 = Z2;
							let t295 = words2(t292);
							t294 = ldj_u32(|j| t293.add(t295[j] as usize) as *const u8);
							x63 = i81357dfff88ca4fe(l, lid0, live, t0.as_ptr(), t294);
							let t296 = addrs_w(x63, live);
							x64 = 0u32;
							let mut t297 = live;
							loop {
								let t298 = splat(x64);
								let t299 = clt_r(t298, x46);
								t297 = t297 & t299;
								if !any(&t297) { break; }
								let t300 = i0961616a02e150d0(l, lid0, t297, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x64);
								let t301 = bits(&t297);
								if t301.count_ones() <= 2 {
									let t302 = words4(x63);
									let t303 = words2(x45);
									let t304 = words4(t300);
									let mut t305 = t301;
									while t305 != 0 {
										let j = t305.trailing_zeros() as usize;
										t305 &= t305 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t302[8 + j] as u64) << 32 | t302[j] as u64) as usize as *const u8, t303[j], x64, ((t304[8 + j] as u64) << 32 | t304[j] as u64) as i64);
									}
								} else {
									let t306 = splat(x64);
									i7c9459bd73b0d288(l, lid0, t297, x63, x45, t306, t300);
								}
								let t307 = t297 & live;
								let t308 = x64;
								x64 = x64.wrapping_add(1u32);
							}
							let mut t309 = Z2;
							let t310 = live & x48;
							let t311 = live & !x48;
							if any(&t310) {
								let t312: R<2>;
								let t313 = bits(&t310);
								if t313.count_ones() <= 2 {
									let mut t314 = [0u32; 8];
									let mut t315 = t313;
									while t315 != 0 {
										let j = t315.trailing_zeros() as usize;
										t315 &= t315 - 1;
										let t316 = i0627ae04eb7e01ae(l, lid0, splat(u32::MAX), x33, x36, x37, x32.wrapping_add(j as u32), x40, x41);
										t314[j] = vgetq_lane_u32::<0>(t316[0]);
									}
									t312 = regs2(t314);
								} else {
									t312 = iff30fdb0aa4d3936(l, lid0, t310, x33, x36, x37, t1, x40, x41);
								}
								let t317 = i88e1b996a67ea61a(l, lid0, t310, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x38, t1, x44, t312, x40, x41);
								t309 = bsl_r(t310, t317, t309);
							}
							{
								t309 = bsl_r(t311, t39, t309);
							}
							x65 = t309;
							let t318 = live & x48;
							if any(&t318) {
								let t319 = splat(4u32);
								let t320 = t319 * x65;
								let t321 = t320 + t182;
								let t322 = t319 * t321;
								let t323 = splat(384u32);
								let t324 = t323 + t322;
								let t325 = ix_on(t318, t324);
								let t326 = ld_u32(x38 as *const u8, t325, 1);
								let t327 = t39 - t326;
								let t328 = bits(&t318);
								if t328.count_ones() <= 2 {
									let t329 = words4(x63);
									let t330 = words2(x45);
									let t331 = words2(x46);
									let t332 = words2(t327);
									let mut t333 = t328;
									while t333 != 0 {
										let j = t333.trailing_zeros() as usize;
										t333 &= t333 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], t331[j], ((t332[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t334 = cat_w(lo(t327), Z2);
									i7c9459bd73b0d288(l, lid0, t318, x63, x45, x46, t334);
								}
							}
							ifdeb45ecfaea103e(l, lid0, live, x63, x45, x58);
							let t335 = live & x59;
							if any(&t335) {
								let t336: R<4>;
								let t337 = bits(&t335);
								if t337.count_ones() <= 2 {
									let mut t338 = [0u32; 16];
									let mut t339 = t337;
									while t339 != 0 {
										let j = t339.trailing_zeros() as usize;
										t339 &= t339 - 1;
										let t340 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t341: u64 = t340 as usize as u64;
										t338[j] = t341 as u32;
										t338[8 + j] = (t341 >> 32) as u32;
									}
									t336 = regs4(t338);
								} else {
									let t342 = if229e26828adcf7e(l, lid0, t335, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t336 = splat64(t342 as usize as u64);
								}
								let t343 = i2fe6d6e82d0ca6d7(l, lid0, t335, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x32, x44, x42);
								let t344 = cne_r(t343, t39);
								let t345: R<2> = R(core::array::from_fn(|r| vshlq_u32(x43[r], vdupq_n_s32((28u32 & 31) as i32))));
								let t346 = splat(1u32);
								let t347 = x45 + t346;
								let t348 = t345 | t347;
								i8a183bad912eee43(l, lid0, t335, t0.as_ptr(), x36, t34.as_ptr(), t336, x43, x60.as_mut_ptr() as *const u8, 0u32, x46, t344, t348);
							}
							let t349: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x58[r]), vreinterpretq_s32_u32(t188[r]))));
							let t350 = x59 & t349;
							let t351 = live & t350;
							{
								let t352: R<4>;
								let t353 = bits(&t351);
								if t353.count_ones() <= 2 {
									let mut t354 = [0u32; 16];
									let mut t355 = t353;
									while t355 != 0 {
										let j = t355.trailing_zeros() as usize;
										t355 &= t355 - 1;
										let t356 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t357: u64 = t356 as usize as u64;
										t354[j] = t357 as u32;
										t354[8 + j] = (t357 >> 32) as u32;
									}
									t352 = regs4(t354);
								} else {
									let t358 = if229e26828adcf7e(l, lid0, t351, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t352 = splat64(t358 as usize as u64);
								}
								let t359: R<4>;
								let t360 = bits(&t351);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 16];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t364: u64 = t363 as usize as u64;
										t361[j] = t364 as u32;
										t361[8 + j] = (t364 >> 32) as u32;
									}
									t359 = regs4(t361);
								} else {
									let t365 = if229e26828adcf7e(l, lid0, t351, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t359 = splat64(t365 as usize as u64);
								}
								let t366 = t359 + splat64(360u64);
								let t367 = lda_u32(t366, t351);
								i85193d83ae7cc128(l, lid0, t351, t352, t367, x43, x63, x45);
							}
						}
					}
				}
			}
		}
	}
}

/// `src_rank`.
pub(super) unsafe fn i0e803e4e02e5bcfa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = i55781b8175661c74(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t15 = Z2;
		let t16 = t9 & t13;
		let t17 = t9 & !t13;
		{
			let t18 = splat(1u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = Z2;
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = x5 + t15;
		x5 = bsl_r(t9, t20, x5);
		let t21 = t9 & live;
		let t22 = splat(1u32);
		let t23 = x6 + t22;
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `ch_view_of`.
pub(super) unsafe fn i0eb8d705886288cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i2d811dd0d40d6ed8(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i2d811dd0d40d6ed8(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = i513bcf6c9d7ca284(l, lid0, live, x3);
			t4 = t5 == x2;
		}
		if t4 {
			res = x3;
			return res;
		}
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `phase_ixmarks`.
pub(super) unsafe fn i0ee6942409955b14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 472);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 472);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 472);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i188bcfe8cc51045a(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = id8bd3836257e5e22(l, lid0, live, x0, x2b, x2i, x5);
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t18 = x3 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t16 + cat_w(t19, Z2);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26 = t25 * x8;
			let t27 = t24 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t22 + cat_w(t28, Z2);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31 = x7 + t30;
			let t32 = splat64(x0 as usize as u64);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t32, t31, 4u32);
			let t34: R<2> = lo(x9);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 472);
			let t37 = splat(1u32);
			let t38 = t36 - t37;
			let t39 = t34 & t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t33 + t41;
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<2> = lo(t44);
			let t46 = splat(!1u32);
			x11 = t45 & t46;
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z2;
			loop {
				let t49 = cgt_r(x12, x10);
				let t50 = x12 + t25;
				let t51 = cgt_r(t50, x6);
				let t52 = t49 & t51;
				t47 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t47[r], t48[r]), t52[r])));
				if !any(&t47) { break; }
				let mut t53 = Z2;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 472);
				let t58 = x5 * t57;
				let t59 = t58 + x12;
				let t60 = t59 - t37;
				let t61 = t40 * t60;
				let t62 = x3 + t61;
				let t63: R<2> = lo(t62);
				let t64 = t55 + cat_w(t63, Z2);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69 = t25 * x13;
				let t70 = t68 + t69;
				let t71: R<2> = lo(t70);
				let t72 = t66 + cat_w(t71, Z2);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<2> = lo(t74);
				let t76 = splat(!1u32);
				let t77 = t75 & t76;
				let t78 = cne_r(t77, x11);
				let t79 = t47 & t78;
				if any(&t79) {
					t53 = t53 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t48[r]), t53[r])));
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 472);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t83x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(4 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<2> = R([vld1q_u32(t83x.as_ptr().add(0)), vld1q_u32(t83x.as_ptr().add(4))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 472);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t87x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(4 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<2> = R([vld1q_u32(t87x.as_ptr().add(0)), vld1q_u32(t87x.as_ptr().add(4))]);
					let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(472))));
					let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(472))));
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t95: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(472))));
					let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(472))));
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
					let t104: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = id8772027bf00a1d9(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109 = t80 & t108;
					if any(&t109) {
						let t110 = splat(48u32);
						let t111 = x7 + t110;
						let t112: R<2>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = words2(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = regs2(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i1c43e472eaa43ec5(l, lid0, t109, t118, t111, 4u32);
						}
						let t119 = t40 * x6;
						let t120 = t112 + t119;
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123 = t122 | t37;
						let t124 = words2(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = t48 | t80;
				}
				let t125: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t48[r])));
				let t126 = x12;
				x12 = x12 + t125;
			}
		}
	}
}

/// `st_side`.
#[inline]
pub(super) unsafe fn i0f1bf1c1546fc93c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `sk_byte`.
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

/// `docs_module`.
pub(super) unsafe fn i0f38248479890c42(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `consolidate_sketch_items_n`.
pub(super) unsafe fn i0f414a7c2a1b770d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = ib8d61d524b324278(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i0f612c864f074189(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(1u32);
		let t4 = ceq_r(x0, t3);
		let t5 = live & t4;
		{
			let t6 = sar64(x1, 18i64 as u32);
			res = bsl_w(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t7 = splat(2u32);
			let t8 = ceq_r(x0, t7);
			let t9 = live & t8;
			{
				let t10 = x1 & splat64(x3 as u64);
				res = bsl_w(t9, t10, res);
				live = live & !t9;
			}
			if any(&live) {
				let t11 = splat(3u32);
				let t12 = ceq_r(x0, t11);
				let t13 = live & t12;
				{
					let t14 = x1 - x2;
					res = bsl_w(t13, t14, res);
					live = live & !t13;
				}
				if any(&live) {
					let t15 = splat(4u32);
					let t16 = ceq_r(x0, t15);
					let t17 = live & t16;
					{
						let t18 = sar64(x1, 18i64 as u32);
						let t19 = sar64(x2, 18i64 as u32);
						let t20 = t18 - t19;
						res = bsl_w(t17, t20, res);
						live = live & !t17;
					}
					if any(&live) {
						let t21 = x1 & splat64(x3 as u64);
						let t22 = x2 & splat64(x3 as u64);
						let t23 = t21 - t22;
						res = bsl_w(live, t23, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wave_head_count_items_n`.
#[inline]
pub(super) unsafe fn i0f9d610d3f7caa08(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `src_get`.
pub(super) unsafe fn i0f9ea253dcd96c4f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 208);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 208);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = id3e70b601818e93f(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 208);
			let t22 = i1298a264b7acbc02(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = bsl_w(t18, t22, t17);
		}
		if any(&t19) {
			let t23 = ib124984319f09d93(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t23, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `merge_enc_items_n`.
pub(super) unsafe fn i0fa1ec94768f789b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `wv_crows`.
pub(super) unsafe fn i0fa3f854973ec0ad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(2u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	x2 = cat_w(lo(t8), Z2);
	let t9 = t0 * x1;
	let t10 = splat(1u32);
	let t11 = t9 + t10;
	let t12 = t0 * t11;
	let t13 = t5 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = sx64(t15);
	x3 = x2 + t16;
	let t17 = eq64(x2, x3);
	let t18 = live & t17;
	{
		let t19 = Z2;
		res = bsl_r(t18, t19, res);
		live = live & !t18;
	}
	if any(&live) {
		let t20 = lt64s(splat64(0i64 as u64), x2);
		let mut t21 = Z2;
		let t22 = live & t20;
		let t23 = live & !t20;
		{
			t21 = bsl_r(t22, t10, t21);
		}
		{
			let t24 = Z2;
			t21 = bsl_r(t23, t24, t21);
		}
		let t25 = lt64s(splat64(0i64 as u64), x3);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t10, t26);
		}
		{
			let t29 = Z2;
			t26 = bsl_r(t28, t29, t26);
		}
		let t30 = t21 + t26;
		res = bsl_r(live, t30, res);
		live = live & !live;
	}
	res
}

/// `wv_cell`.
pub(super) unsafe fn i1054e3d944f18884(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x5, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(6u32);
		let t4 = ceq_r(x3, t3);
		let t5 = live & t4;
		{
			let t6 = x1 + splat64(16u64);
			let t7 = lda_u64(t6, t5);
			let t8 = splat(1u32);
			let t9 = ceq_r(x5, t8);
			let mut t10 = Z2;
			let t11 = t5 & t9;
			let t12 = t5 & !t9;
			{
				let t13 = splat(320u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(324u32);
				t10 = bsl_r(t12, t14, t10);
			}
			let t15: R<2> = lo(t10);
			let t16 = t7 + cat_w(t15, Z2);
			let t17 = lda_u32(t16, t5);
			let t18 = cat_w(lo(t17), Z2);
			res = bsl_w(t5, t18, res);
			live = live & !t5;
		}
		if any(&live) {
			let t19 = splat(1u32);
			let t20 = cle_r(x3, t19);
			let t21 = splat(2u32);
			let t22 = ceq_r(x5, t21);
			let t23 = t20 & t22;
			let t24 = live & t23;
			if any(&t24) {
				let t25: R<2>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words2(x4);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = ic94014b60cd41b88(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = vgetq_lane_u32::<0>(t31[0]);
					}
					t25 = regs2(t29);
				} else {
					t25 = icb4d0604e86c9b86(l, lid0, t24, x1, x4);
				}
				let t32 = splat(4u32);
				let t33 = t32 * t25;
				let t34 = splat(576u32);
				let t35 = t34 + t33;
				let t36 = ix_on(t24, t35);
				let t37 = ld_u32(x0 as *const u8, t36, 1);
				let t38 = cat_w(lo(t37), Z2);
				res = bsl_w(t24, t38, res);
				live = live & !t24;
			}
			if any(&live) {
				let t39 = ceq_r(x3, t0);
				let t40 = splat(3u32);
				let t41 = ceq_r(x5, t40);
				let t42 = t39 & t41;
				let t43 = live & t42;
				if any(&t43) {
					let t44 = x1 + splat64(8u64);
					let t45 = lda_u64(t44, t43);
					let t46 = x1 + splat64(32u64);
					let t47 = x1 + splat64(8u64);
					let t48 = lda_u64(t47, t43);
					let t49: R<2>;
					let t50 = bits(&t43);
					if t50.count_ones() <= 2 {
						let t51 = words4(t45);
						let t52 = words4(t46);
						let t53 = words4(t48);
						let t54 = words2(x4);
						let mut t55 = [0u32; 8];
						let mut t56 = t50;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i5fdd9a208a527fee(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
						}
						t49 = regs2(t55);
					} else {
						t49 = i90f42f751b201633(l, lid0, t43, t45, t46, t48, x4);
					}
					let t58 = cat_w(lo(t49), Z2);
					res = bsl_w(t43, t58, res);
					live = live & !t43;
				}
				if any(&live) {
					let t59 = ceq_r(x3, t0);
					let t60 = splat(4u32);
					let t61 = ceq_r(x5, t60);
					let t62 = t59 & t61;
					let t63 = live & t62;
					if any(&t63) {
						let t64 = x1 + splat64(8u64);
						let t65 = lda_u64(t64, t63);
						let t66 = x1 + splat64(32u64);
						let t67 = x1 + splat64(8u64);
						let t68 = lda_u64(t67, t63);
						let t69: R<2>;
						let t70 = bits(&t63);
						if t70.count_ones() <= 2 {
							let t71 = words4(t65);
							let t72 = words4(t66);
							let t73 = words4(t68);
							let t74 = words2(x4);
							let mut t75 = [0u32; 8];
							let mut t76 = t70;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = i89ecdd1e5da931ef(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, ((t72[8 + j] as u64) << 32 | t72[j] as u64) as u64 as usize as *const u8, ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j]);
								t75[j] = vgetq_lane_u32::<0>(t77[0]);
							}
							t69 = regs2(t75);
						} else {
							t69 = i530db00bece45f47(l, lid0, t63, t65, t66, t68, x4);
						}
						let t78 = cat_w(lo(t69), Z2);
						res = bsl_w(t63, t78, res);
						live = live & !t63;
					}
					if any(&live) {
						let t79 = ceq_r(x3, t21);
						let t80 = ceq_r(x3, t40);
						let t81 = t79 | t80;
						let t82 = ceq_r(x5, t19);
						let t83 = t81 & t82;
						let t84 = live & t83;
						if any(&t84) {
							let t85: R<2>;
							let t86 = bits(&t84);
							if t86.count_ones() <= 2 {
								let t87 = words4(x1);
								let t88 = words2(x4);
								let mut t89 = [0u32; 8];
								let mut t90 = t86;
								while t90 != 0 {
									let j = t90.trailing_zeros() as usize;
									t90 &= t90 - 1;
									let t91 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
									t89[j] = vgetq_lane_u32::<0>(t91[0]);
								}
								t85 = regs2(t89);
							} else {
								t85 = ic310a2dfe5f706f2(l, lid0, t84, x1, x4);
							}
							x6 = t85;
							let t92 = splat(4294967295u32);
							let t93 = ceq_r(x6, t92);
							let mut t94 = Z4;
							let t95 = t84 & t93;
							let t96 = t84 & !t93;
							{
								let t97 = splat64(((-1i32) as i64) as u64);
								t94 = bsl_w(t95, t97, t94);
							}
							{
								let t98 = cat_w(lo(x6), Z2);
								t94 = bsl_w(t96, t98, t94);
							}
							res = bsl_w(t84, t94, res);
							live = live & !t84;
						}
						if any(&live) {
							let t99 = ceq_r(x3, t21);
							let t100 = ceq_r(x5, t21);
							let t101 = t99 & t100;
							let t102 = live & t101;
							if any(&t102) {
								let t103: R<2>;
								let t104 = bits(&t102);
								if t104.count_ones() <= 2 {
									let t105 = words4(x1);
									let t106 = words2(x4);
									let mut t107 = [0u32; 8];
									let mut t108 = t104;
									while t108 != 0 {
										let j = t108.trailing_zeros() as usize;
										t108 &= t108 - 1;
										let t109 = i32e2c8b767796e8d(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8, t106[j]);
										t107[j] = vgetq_lane_u32::<0>(t109[0]);
									}
									t103 = regs2(t107);
								} else {
									t103 = i34579723de235c53(l, lid0, t102, x1, x4);
								}
								let t110 = splat(111u32);
								let t111 = t110 + t103;
								let t112 = t60 * t111;
								let t113 = splat(576u32);
								let t114 = t113 + t112;
								let t115 = ix_on(t102, t114);
								let t116 = ld_u32(x0 as *const u8, t115, 1);
								let t117 = cat_w(lo(t116), Z2);
								res = bsl_w(t102, t117, res);
								live = live & !t102;
							}
							if any(&live) {
								let t118 = ceq_r(x3, t40);
								let t119 = ceq_r(x5, t40);
								let t120 = t118 & t119;
								let t121 = live & t120;
								if any(&t121) {
									let t122: R<2>;
									let t123 = bits(&t121);
									if t123.count_ones() <= 2 {
										let t124 = words4(x1);
										let t125 = words2(x4);
										let mut t126 = [0u32; 8];
										let mut t127 = t123;
										while t127 != 0 {
											let j = t127.trailing_zeros() as usize;
											t127 &= t127 - 1;
											let t128 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j]);
											t126[j] = vgetq_lane_u32::<0>(t128[0]);
										}
										t122 = regs2(t126);
									} else {
										t122 = ic310a2dfe5f706f2(l, lid0, t121, x1, x4);
									}
									x7 = t122;
									let t129 = splat(4294967295u32);
									let t130 = ceq_r(x7, t129);
									let mut t131 = Z4;
									let t132 = t121 & t130;
									let t133 = t121 & !t130;
									{
										let t134 = splat64(((-1i32) as i64) as u64);
										t131 = bsl_w(t132, t134, t131);
									}
									if any(&t133) {
										let t135: R<4>;
										let t136 = bits(&t133);
										if t136.count_ones() <= 2 {
											let t137 = words4(x1);
											let t138 = words2(x7);
											let t139 = words2(x4);
											let mut t140 = [0u32; 16];
											let mut t141 = t136;
											while t141 != 0 {
												let j = t141.trailing_zeros() as usize;
												t141 &= t141 - 1;
												let t142 = if144a67911611a8c(l, lid0, splat(u32::MAX), ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8, t138[j], t139[j]);
												t140[j] = vgetq_lane_u32::<0>(t142[0]);
												t140[8 + j] = vgetq_lane_u32::<0>(t142[2]);
											}
											t135 = regs4(t140);
										} else {
											t135 = iceec65d8e458f02f(l, lid0, t133, x1, x7, x4);
										}
										t131 = bsl_w(t133, t135, t131);
									}
									res = bsl_w(t121, t131, res);
									live = live & !t121;
								}
								if any(&live) {
									let t143 = ceq_r(x3, t60);
									let t144 = ceq_r(x5, t21);
									let t145 = t143 & t144;
									let t146 = live & t145;
									if any(&t146) {
										let t147: R<2>;
										let t148 = bits(&t146);
										if t148.count_ones() <= 2 {
											let t149 = words4(x1);
											let t150 = words2(x4);
											let mut t151 = [0u32; 8];
											let mut t152 = t148;
											while t152 != 0 {
												let j = t152.trailing_zeros() as usize;
												t152 &= t152 - 1;
												let t153 = i70eaec09a0f80a70(l, lid0, splat(u32::MAX), ((t149[8 + j] as u64) << 32 | t149[j] as u64) as usize as *const u8, t150[j]);
												t151[j] = t153;
											}
											t147 = regs2(t151);
										} else {
											t147 = i39548da37fca9810(l, lid0, t146, x1, x4);
										}
										let t154 = cat_w(lo(t147), Z2);
										res = bsl_w(t146, t154, res);
										live = live & !t146;
									}
									if any(&live) {
										let t155 = splat(5u32);
										let t156 = ceq_r(x3, t155);
										let t157 = ceq_r(x5, t21);
										let t158 = t156 & t157;
										let t159 = live & t158;
										if any(&t159) {
											x8 = splat64(0i64 as u64);
											let t160 = i1dc5c459407e1b9f(l, lid0, t159, x1, x4, &mut x8);
											let t161 = t159 & t160;
											{
												res = bsl_w(t161, x8, res);
												live = live & !t161;
											}
											let t162 = t159 & live;
											if any(&t162) {
												let t163: R<2>;
												let t164 = bits(&t162);
												if t164.count_ones() <= 2 {
													let t165 = words4(x1);
													let t166 = words2(x4);
													let mut t167 = [0u32; 8];
													let mut t168 = t164;
													while t168 != 0 {
														let j = t168.trailing_zeros() as usize;
														t168 &= t168 - 1;
														let t169 = i4cc6d9b977b01ede(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j]);
														t167[j] = t169;
													}
													t163 = regs2(t167);
												} else {
													t163 = i407c215275aceecd(l, lid0, t162, x1, x4);
												}
												let t170 = cat_w(lo(t163), Z2);
												res = bsl_w(t162, t170, res);
												live = live & !t162;
											}
										}
										if any(&live) {
											let t171 = cat_w(lo(x4), Z2);
											res = bsl_w(live, t171, res);
											live = live & !live;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `doc_of`.
pub(super) unsafe fn i1067075585380cd5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 168] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut x3_24: u64 = 0;
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	x3_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i323be7dac61bcedc(l, lid0, live, t0, x3_0, t1, x3_16, x3_24, t2, t3);
	res = (t4.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `wv_refuse`.
#[inline]
pub(super) unsafe fn i10913eb7e59903ec(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(324u64);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x2))));
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `wave_seed_seed_items_inner`.
pub(super) unsafe fn i10b392521384f17e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i5b137d304374a4cc(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i5b137d304374a4cc(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `runs_net`.
#[inline]
pub(super) unsafe fn i112c079a76b89b28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = ic972f38fd6cce83b(l, lid0, live, x0, t0);
	return res;
}

/// `claim`.
pub(super) unsafe fn i112efd64e3ee41a7(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x5 + x3;
		let t3 = splat(1u32);
		let t4 = t2 - t3;
		let t5 = x3 - t3;
		let t6 = !t5;
		x6 = t4 & t6;
		let t7: R<2> = lo(x6);
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t7, Z2) + cat_w(t8, Z2);
		let t10 = i2157be426e72becd(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = x6 + x2;
			x7 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x4 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t15)))));
			let t16 = ceq_r(x7, x5);
			let t17 = t14 & t16;
			{
				res = bsl_r(t17, x6, res);
				live = live & !t17;
			}
			let t18 = t14 & live;
			if any(&t18) {
				x5 = x7;
			}
		}
		let t19 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i1138100ff4ca0f4d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
	}
}

/// `ix_place_pass`.
pub(super) unsafe fn i113a2dbbc424aa5c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = t0 * x7;
	let t2 = x8 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x3 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = x1 + splat64(x2 as u64);
	let t7 = lda_u32(t6, live);
	let t8 = idc5565a16b2a2c63(l, lid0, live, x0b, x0i, x3, x8, x6, t7, x7);
	let t9 = t0 * t8;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t5);
}

