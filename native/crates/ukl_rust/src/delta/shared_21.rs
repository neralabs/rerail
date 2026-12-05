//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_count_inner`.
pub(super) unsafe fn i6f9af16adb5223e7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x33 = [[0u8; 200]; 8];
	let mut x37 = [[0u8; 136]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: *const u8 = core::ptr::null();
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x34, mut x35, mut x36, mut x38] = [Z2; 4];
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
		let t12 = splat(4294967295u32);
		x35 = t12;
		let t13 = t0.as_ptr();
		let t14 = x33.as_mut_ptr() as *const u8;
		x36 = i4fe95573ab0ad8bd(l, lid0, live, t13, arg1, arg2, t1, t14, 0u32, &mut x34);
		let t15 = words2(live);
		for j in 0..8 { if t15[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t16 = words2(live);
		for j in 0..8 { if t16[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t17 = Z2;
		let t18 = iota(0u32);
		let t19 = words2(t18);
		stj_u32(live, t17, |j| ((x37.as_mut_ptr() as *const u8) as *mut u8).add(t19[j] as usize * 136));
		let t20 = words2(live);
		for j in 0..8 { if t20[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t21 = words2(t18);
		stj_u32(live, t17, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 136));
		let t22 = words2(live);
		for j in 0..8 { if t22[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t23 = splat64(0u64);
		let t24 = words2(t18);
		stj_u64(live, t23, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t24[j] as usize * 136));
		let t25 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t26 = words2(t18);
		stj_u8(live, t25, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t26[j] as usize * 136));
		let t27 = splat(0i32 as u32);
		let t28 = words2(t18);
		stj_u32(live, t27, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t28[j] as usize * 136));
		let t29 = x33.as_mut_ptr() as *const u8;
		let t30 = x37.as_mut_ptr() as *const u8;
		x38 = iea42da4e445f8c9a(l, lid0, live, t29, 0u32, t30, 0u32, x36, &mut x35);
		x39 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x40 = i37de4d65f9a48ba9(l, lid0, live, t0.as_ptr(), arg2);
		x41 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x42 = i6416d751ff0676a5(l, lid0, live, x40);
		x43 = 0u32;
		loop {
			if !(x43 < 8u32) { break; }
			let t31 = ix_on(live, t18);
			let t32 = ld_u32((x37.as_mut_ptr() as *const u8).wrapping_add((x43 as u64).wrapping_mul(4u64) as usize) as *const u8, t31, 136);
			let t33 = ia4ac07dfdbc72a06(l, lid0, live, x42);
			let t34: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x43).wrapping_mul(4u32).wrapping_add(t33)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t35 = words2(t34);
			stj_u32(live, t32, |j| (x39 as *mut u8).add(t35[j] as usize * 1));
			let t36 = x43;
			x43 = x43.wrapping_add(1u32);
		}
		let t37 = cne_r(x38, t12);
		let t38 = live & t37;
		{
			let t39: R<2>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x42);
					t41[j] = t43;
				}
				t39 = regs2(t41);
			} else {
				let t44 = ia4ac07dfdbc72a06(l, lid0, t38, x42);
				t39 = splat(t44);
			}
			let t45: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t46 = t39 + t45;
			let t47 = words2(t46);
			stj_u32(t38, t12, |j| (x39 as *mut u8).add(t47[j] as usize * 1));
		}
	}
}

/// `wv_known`.
pub(super) unsafe fn i6fc59f1b4ef46230(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(4u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7 = splat(5u32);
	let t8 = ceq_r(x2, t7);
	res = t6 | t8;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline]
pub(super) unsafe fn i6febb20068fdc779(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i55f9ebaafbad9858(l, lid0, live, x0, x1);
	return res;
}

/// `probe_val`.
pub(super) unsafe fn i6ff592d4c0c90ba2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0: i64;
	if (((x0.wrapping_add(176usize) as *const *const u8).read_unaligned()) == (((0u64) as u64 as usize as *const u8))) {
		let t1: i64;
		if ((x1) == (0u32)) {
			t1 = (x0.wrapping_add(264usize) as *const i64).read_unaligned();
		} else {
			t1 = (x0.wrapping_add(272usize) as *const i64).read_unaligned();
		}
		t0 = t1;
	} else {
		let t2: u32 = ((x0.wrapping_add(288usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
		t0 = i6f40dc79b0e1cf37(l, lid0, live, (x0.wrapping_add(176usize) as *const *const u8).read_unaligned(), (x0.wrapping_add(296usize) as *const u32).read_unaligned(), t2);
	}
	res = t0;
	return res;
}

/// `rr_of`.
pub(super) unsafe fn i7062cb74cd60d29a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = words4(t0);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t1[8 + j] as u64) << 32 | t1[j] as u64) as u64 as usize as *const u8); }
	let t3 = x2 + x3;
	let t4 = words4(t3);
	let t5 = bits(&live);
	if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as u64 as usize as *const u8); }
	let t6 = words4(x5);
	let t7 = bits(&live);
	if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t8: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	let t9 = splat64(t8 as usize as u64);
	let t10 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as usize as u64);
	idcdaea927c1f45aa(l, lid0, live, t9, x4, t10);
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `clif_f17_number`.
pub(super) unsafe fn i70639f1bb63d1633(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((28u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	x4 = lo(t2);
	let t3 = x1 + splat64((76u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	x5 = lda_u32(t3, live);
	let t4 = clt_r(x4, x5);
	let t5 = live & t4;
	{
		res = bsl_r(t5, x4, res);
		live = live & !t5;
	}
	if any(&live) {
		let t6 = x4 - x5;
		let t7 = x1 + splat64((80u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
		let t8 = lda_u32(t7, live);
		let t9 = t6 * t8;
		let t10 = x5 + t9;
		let t11: R<2>;
		let t12 = bits(&live);
		let t13 = words4(x0);
		let t14 = words4(x1);
		let t15 = words4(x2);
		let t16 = words2(x3);
		let mut t17 = [0u32; 8];
		let mut t18 = t12;
		while t18 != 0 {
			let j = t18.trailing_zeros() as usize;
			t18 &= t18 - 1;
			let t19 = ib6c209cf5bbf4463(l, lid0, ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, 0u32, t16[j]);
			t17[j] = t19;
		}
		t11 = regs2(t17);
		let t20 = t10 + t11;
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `enc_raw`.
pub(super) unsafe fn i706fb1effe33b2d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 32);
		let t8 = t7 + x2;
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t9, 32);
		let t11 = i07ac1244e818bf56(l, lid0, t5, x0b, x0i, t8, t10);
		res = bsl_w(t5, t11, res);
		live = live & !t5;
	}
	if any(&live) {
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x1b as *const u8, t12, 32);
		let t14 = splat(1u32);
		let t15 = ceq_r(t13, t14);
		let t16 = live & t15;
		if any(&t16) {
			let t17 = ix_on(t16, t0);
			let t18 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t17, 32);
			let t19: R<2>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let t21 = words2(t18);
				let t22 = words2(x2);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i025cb0b47af023ae(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t21[j], t22[j]);
					t23[j] = t25;
				}
				t19 = regs2(t23);
			} else {
				t19 = i1e07835a0386f0a0(l, lid0, t16, x0b, x0i, t18, x2);
			}
			let t26 = iota(x0i);
			let t27 = ix_on(t16, t26);
			let t28 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(184u64 as usize) as *const u8, t27, 352);
			let t29 = ix_on(t16, t0);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 32);
			let t31: R<2>;
			let t32 = bits(&t16);
			if t32.count_ones() <= 2 {
				let t33 = words4(t28);
				let t34 = words2(t30);
				let mut t35 = [0u32; 8];
				let mut t36 = t32;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ife423366230c8253(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j]);
					t35[j] = t37;
				}
				t31 = regs2(t35);
			} else {
				t31 = i01c3737e505defc3(l, lid0, t16, t28, t30);
			}
			let t38 = i07ac1244e818bf56(l, lid0, t16, x0b, x0i, t19, t31);
			res = bsl_w(t16, t38, res);
			live = live & !t16;
		}
		if any(&live) {
			let t39 = ix_on(live, t0);
			let t40 = ld_u32(x1b as *const u8, t39, 32);
			let t41 = splat(2u32);
			let t42 = ceq_r(t40, t41);
			let t43 = live & t42;
			if any(&t43) {
				let t44 = ix_on(t43, t0);
				let t45 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t44, 32);
				let t46: R<2>;
				let t47 = bits(&t43);
				if t47.count_ones() <= 2 {
					let t48 = words2(t45);
					let t49 = words2(x2);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i025cb0b47af023ae(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t48[j], t49[j]);
						t50[j] = t52;
					}
					t46 = regs2(t50);
				} else {
					t46 = i1e07835a0386f0a0(l, lid0, t43, x0b, x0i, t45, x2);
				}
				let t53 = cat_w(lo(t46), Z2);
				res = bsl_w(t43, t53, res);
				live = live & !t43;
			}
			if any(&live) {
				let t54 = ix_on(live, t0);
				let t55 = ld_u32(x1b as *const u8, t54, 32);
				let t56 = splat(3u32);
				let t57 = ceq_r(t55, t56);
				let t58 = live & t57;
				if any(&t58) {
					let t59 = iota(x0i);
					let t60 = ix_on(t58, t59);
					let t61 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t60, 352);
					let t62 = ix_on(t58, t59);
					let t63 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(56u64 as usize) as *const u8, t62, 352);
					let t64 = ix_on(t58, t0);
					let t65 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t64, 32);
					let t66 = ix_on(t58, t59);
					let t67 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t66, 352);
					let t68 = t65 * t67;
					let t69 = t68 + x2;
					let t70 = splat(8u32);
					let t71 = t70 * t69;
					let t72 = t63 + t71;
					let t73: R<2> = lo(t72);
					let t74 = t61 + cat_w(t73, Z2);
					let t75 = lda_u64(t74, t58);
					res = bsl_w(t58, t75, res);
					live = live & !t58;
				}
				if any(&live) {
					let t76 = iota(x0i);
					let t77 = ix_on(live, t76);
					let t78 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t77, 352);
					let t79 = ix_on(live, t76);
					let t80 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(52u64 as usize) as *const u8, t79, 352);
					let t81 = ix_on(live, t0);
					let t82 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t81, 32);
					let t83 = ix_on(live, t76);
					let t84 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t83, 352);
					let t85 = t84 + t14;
					let t86 = t82 * t85;
					let t87 = t86 + x2;
					let t88 = splat(4u32);
					let t89 = t88 * t87;
					let t90 = t80 + t89;
					let t91: R<2> = lo(t90);
					let t92 = t78 + cat_w(t91, Z2);
					let t93 = lda_u32(t92, live);
					let t94 = cat_w(lo(t93), Z2);
					res = bsl_w(live, t94, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `packed_col`.
#[inline]
pub(super) unsafe fn i709023ec907c37f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i70e4e772d8b70194(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = ib8a5cfb10f5b178a(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i92c07ec605e27bd4(l, lid0, live, x0b, x0i);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words2(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = i6f108149736d4ed5(l, lid0, t5, x2);
		}
		let t17 = words2(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<2>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = words2(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ied72f917e0f65c5c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(280)), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = iabe0aabb0a2fc470(l, lid0, t5, x0b, x0i, t19);
		}
		let t26 = words2(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = ix_on(t5, t2);
		let t28 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t27, 80);
		let t29: R<2>;
		let t30 = bits(&t5);
		if t30.count_ones() <= 2 {
			let t31 = words4(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			t29 = ibac6f3f262721009(l, lid0, t5, x2);
		}
		let t35 = t28 + t29;
		let t36 = words2(t2);
		stj_u32(t5, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		let t37 = x2 + splat64(344u64);
		let t38: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = words2(t2);
		stj_u32(t5, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t40[j] as usize * 80));
		let t41 = x2 + splat64(348u64);
		let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
		let t44 = words2(t2);
		stj_u32(t5, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t44[j] as usize * 80));
		let t45 = x2 + splat64(344u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t47 = t45 + splat64(48u64);
		let t48: [usize; 8] = core::array::from_fn(|j| t46[j].wrapping_add(48u64 as u64 as usize));
		let t49 = words2(t2);
		stj_u64(t5, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t49[j] as usize * 80));
		let t50 = splat64(0u64);
		let t51 = words2(t2);
		stj_u64(t5, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t51[j] as usize * 80));
		let t52 = Z2;
		let t53 = words2(t2);
		stj_u32(t5, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t53[j] as usize * 80));
		let t54 = words2(t5);
		for j in 0..8 { if t54[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		let t55 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t56 = words2(t2);
		stj_u8(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t56[j] as usize * 80));
		let t57 = x2 + splat64(336u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words2(t2);
		stj_u64(live, t60, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t61[j] as usize * 80));
		let t62 = x2 + splat64(344u64);
		let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t64 = ldj_u64(|j| (t63[j] as *const u8) as *const u8);
		let t65 = x2 + t64;
		let t66 = words2(t2);
		stj_u64(live, t65, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t66[j] as usize * 80));
		let t67 = x2 + splat64(352u64);
		let t68: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
		let t70 = x2 + t69;
		let t71 = words2(t2);
		stj_u64(live, t70, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 80));
		let t72 = ix_on(live, t2);
		let t73 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t72, 80);
		let t74: R<2>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let t76 = words4(t73);
			let mut t77 = [0u32; 8];
			let mut t78 = t75;
			while t78 != 0 {
				let j = t78.trailing_zeros() as usize;
				t78 &= t78 - 1;
				let t79 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8);
				t77[j] = t79;
			}
			t74 = regs2(t77);
		} else {
			t74 = ied1a1717c6a5b3c8(l, lid0, live, t73);
		}
		let t80 = words2(t2);
		stj_u32(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t80[j] as usize * 80));
		let t81 = x2 + splat64(444u64);
		let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
		let t84 = words2(t2);
		stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t84[j] as usize * 80));
		let t85 = ix_on(live, t2);
		let t86 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t85, 80);
		let t87 = Z2;
		let t88 = cne_r(t86, t87);
		let t89 = x2 + splat64(392u64);
		let t90: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t91 = ldj_u64(|j| (t90[j] as *const u8) as *const u8);
		let t92 = ne64(t91, splat64(0u64));
		let t93 = t88 & t92;
		let mut t94 = Z4;
		let t95 = live & t93;
		let t96 = live & !t93;
		{
			let t97 = x2 + splat64(392u64);
			let t98: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = x2 + t99;
			t94 = bsl_w(t95, t100, t94);
		}
		{
			let t101 = splat64(0u64);
			t94 = bsl_w(t96, t101, t94);
		}
		let t102 = words2(t2);
		stj_u64(live, t94, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t102[j] as usize * 80));
		let t103: R<2>;
		let t104 = bits(&live);
		if t104.count_ones() <= 2 {
			let t105 = words4(x2);
			let mut t106 = [0u32; 8];
			let mut t107 = t104;
			while t107 != 0 {
				let j = t107.trailing_zeros() as usize;
				t107 &= t107 - 1;
				let t108 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
				t106[j] = t108;
			}
			t103 = regs2(t106);
		} else {
			t103 = i80d312a2d43f62e0(l, lid0, live, x2);
		}
		let t109 = words2(t2);
		stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t109[j] as usize * 80));
		let t110 = ix_on(live, t2);
		let t111 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t110, 80);
		let t112 = t111 + splat64(4u64);
		let t113 = lda_u32(t112, live);
		let t114 = splat(64u32);
		let t115 = t113 & t114;
		let t116 = cne_r(t115, t87);
		let mut t117 = Z2;
		let t118 = live & t116;
		let t119 = live & !t116;
		if any(&t118) {
			let t120 = ix_on(t118, t2);
			let t121 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t120, 80);
			let t122 = t121 + splat64(208u64);
			let t123 = lda_u32(t122, t118);
			t117 = bsl_r(t118, t123, t117);
		}
		{
			let t124 = splat(4294967295u32);
			t117 = bsl_r(t119, t124, t117);
		}
		let t125 = words2(t2);
		stj_u32(live, t117, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t125[j] as usize * 80));
		let t126 = x2 + splat64(432u64);
		let t127: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t128 = ldj_u32(|j| (t127[j] as *const u8) as *const u8);
		let t129 = words2(t2);
		stj_u32(live, t128, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t129[j] as usize * 80));
		let t130 = x2 + splat64(436u64);
		let t131: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t132 = ldj_u32(|j| (t131[j] as *const u8) as *const u8);
		let t133 = words2(t2);
		stj_u32(live, t132, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t133[j] as usize * 80));
		let t134 = x2 + splat64(432u64);
		let t135: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t136 = t134 + splat64(48u64);
		let t137: [usize; 8] = core::array::from_fn(|j| t135[j].wrapping_add(48u64 as u64 as usize));
		let t138 = words2(t2);
		stj_u64(live, t136, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t138[j] as usize * 80));
		let t139 = words2(live);
		for j in 0..8 { if t139[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i70eaec09a0f80a70(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i70f3ea17705bc53e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_get(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x2)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(0u64))));
	return res;
}

/// `k0_reindex`.
pub(super) unsafe fn i7118e22181b78176(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = Z2;
		let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t6 = words2(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		x5 = x5.wrapping_add(x3);
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z2;
	let t10 = ceq_r(t8, t9);
	let t11 = live & t10;
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14 = clt_r(x7, t13);
			let t15 = t14 & t11;
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17 = x7 + t16;
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20 = cle_r(t19, t16);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24 = cne_r(t22, t23);
			let t25 = t20 & t24;
			let t26 = t25 & t11;
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = words2(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					i906f63a611486244(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<2>;
			let t31 = bits(&t11);
			let t32 = words2(x7);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i691bc2074e04df60(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = regs2(t33);
			x7 = t30;
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
}

/// `wave_source_write_items_inner`.
pub(super) unsafe fn i7171464b3a5f82ae(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i64dbdeb2223fdae1(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i64dbdeb2223fdae1(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `same_key`.
pub(super) unsafe fn i71b9166436376f9d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x2);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<2> = lo(t3);
		let t5 = splat(15u32);
		x6 = t4 & t5;
		let t6 = i0f9ea253dcd96c4f(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = i0f9ea253dcd96c4f(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9 = t0 & t8;
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t0 & live;
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = live & !live;
	}
	res
}

/// `probe_cmp`.
pub(super) unsafe fn i71c89ad1aa179094(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = i1f7911cc5fc8b50a(l, lid0, t0, x0, t9);
		}
		x5 = ie8e3c64f64f3d5a7(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = if5b4bcc41cd9f87d(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `enc_form`.
pub(super) unsafe fn i71d15240d8745ba2(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> i64 {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	if ((x0) == (0u32)) {
		res = x1;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1.wrapping_shr(18i64 as u32);
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 & x3;
		return res;
	}
	if ((x0) == (3u32)) {
		res = (x1 as u64).wrapping_sub(x2 as u64) as i64;
		return res;
	}
	if ((x0) == (4u32)) {
		res = (x1.wrapping_shr(18i64 as u32) as u64).wrapping_sub(x2.wrapping_shr(18i64 as u32) as u64) as i64;
		return res;
	}
	res = (x1 & x3).wrapping_sub(x2 & x3);
	return res;
}

/// `wv_same`.
pub(super) unsafe fn i71f3d8a6ec87dc0c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = i5ad524bd31389b49(l, lid0, live, t5, t4, t6);
	let t7 = iff30fdb0aa4d3936(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8 = ceq_r(t7, x9);
	let t9 = live & t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = icbe997ebadc373c4(l, lid0, t9, t17, x13);
		}
		let t18: R<2>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = words2(x8);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = icbe997ebadc373c4(l, lid0, t9, t24, x8);
		}
		let t25 = ceq_r(t11, t18);
		t10 = bsl_r(t9, t25, t10);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<2>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = words2(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = regs2(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = icbe997ebadc373c4(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35 = clt_r(t34, t27);
		let t36 = t35 & x14;
		t26 = t26 & t36;
		if !any(&t26) { break; }
		let t37 = i0961616a02e150d0(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i0961616a02e150d0(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = bsl_r(t26, t39, x14);
		let t40 = t26 & live;
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `ch_before`.
pub(super) unsafe fn i71fc5231e12c376c(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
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

/// `rr_entry`.
pub(super) unsafe fn i720f0686bd30d46f(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = (*x0)[1];
	let t2 = i87129fac9eadec58(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), t1, x1);
	let t3 = splat(4u32);
	let t4 = t3 * t2;
	let t5 = splat(336u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = (*x0)[3] + cat_w(t7, Z2);
	res = lda_u32(t8, live);
	return res;
}

/// `blk`.
pub(super) unsafe fn i722fb90b65ee32d6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 352);
	let t3 = ic13d6738071b550a(l, lid0, live, t2, x1);
	let t4 = t3 + splat64(16u64);
	x2 = lda_u64(t4, live);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t5, 352);
	let t7 = t6 + splat64(0u64.wrapping_mul(4u64));
	let t8 = lda_u32(t7, live);
	let t9 = shr64(x2, 32u64 as u32);
	let t10: R<2> = lo(t9);
	let t11 = ceq_r(t8, t10);
	let mut t12 = Z4;
	let t13 = live & t11;
	let t14 = live & !t11;
	if any(&t13) {
		let t15 = ix_on(t13, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 352);
		let t17 = ix_on(t13, t0);
		let t18 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t17, 352);
		let t19 = t18 + splat64(1u64.wrapping_mul(4u64));
		let t20 = lda_u32(t19, t13);
		let t21: R<2> = lo(t20);
		let t22 = t16 - cat_w(t21, Z2);
		t12 = bsl_w(t13, t22, t12);
	}
	if any(&t14) {
		let t23 = ix_on(t14, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t23, 352);
		let t25 = t24 + splat64(0u64.wrapping_mul(4u64));
		let t26 = lda_u32(t25, t14);
		let t27 = Z2;
		let t28 = ceq_r(t26, t27);
		let mut t29 = Z4;
		let t30 = t14 & t28;
		let t31 = t14 & !t28;
		{
			let t32 = splat64(0u64);
			t29 = bsl_w(t30, t32, t29);
		}
		if any(&t31) {
			let t33 = ix_on(t31, t0);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t33, 352);
			let t35 = t34 + splat64(2u64.wrapping_mul(4u64));
			let t36 = lda_u32(t35, t31);
			let t37 = shr64(x2, 32u64 as u32);
			let t38: R<2> = lo(t37);
			let t39 = ceq_r(t36, t38);
			let mut t40 = Z4;
			let t41 = t31 & t39;
			let t42 = t31 & !t39;
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t43, 352);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t45, 352);
				let t47 = t46 + splat64(3u64.wrapping_mul(4u64));
				let t48 = lda_u32(t47, t41);
				let t49: R<2> = lo(t48);
				let t50 = t44 - cat_w(t49, Z2);
				t40 = bsl_w(t41, t50, t40);
			}
			if any(&t42) {
				let t51 = ix_on(t42, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t51, 352);
				let t53 = t52 + splat64(2u64.wrapping_mul(4u64));
				let t54 = lda_u32(t53, t42);
				let t55 = ceq_r(t54, t27);
				let mut t56 = Z4;
				let t57 = t42 & t55;
				let t58 = t42 & !t55;
				{
					let t59 = splat64(0u64);
					t56 = bsl_w(t57, t59, t56);
				}
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t60, 352);
					let t62 = t61 + splat64(4u64.wrapping_mul(4u64));
					let t63 = lda_u32(t62, t58);
					let t64 = shr64(x2, 32u64 as u32);
					let t65: R<2> = lo(t64);
					let t66 = ceq_r(t63, t65);
					let mut t67 = Z4;
					let t68 = t58 & t66;
					let t69 = t58 & !t66;
					if any(&t68) {
						let t70 = ix_on(t68, t0);
						let t71 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t70, 352);
						let t72 = ix_on(t68, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t72, 352);
						let t74 = t73 + splat64(5u64.wrapping_mul(4u64));
						let t75 = lda_u32(t74, t68);
						let t76: R<2> = lo(t75);
						let t77 = t71 - cat_w(t76, Z2);
						t67 = bsl_w(t68, t77, t67);
					}
					if any(&t69) {
						let t78 = ix_on(t69, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t78, 352);
						let t80 = t79 + splat64(4u64.wrapping_mul(4u64));
						let t81 = lda_u32(t80, t69);
						let t82 = ceq_r(t81, t27);
						let mut t83 = Z4;
						let t84 = t69 & t82;
						let t85 = t69 & !t82;
						{
							let t86 = splat64(0u64);
							t83 = bsl_w(t84, t86, t83);
						}
						if any(&t85) {
							let t87 = ix_on(t85, t0);
							let t88 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t87, 352);
							let t89 = t88 + splat64(6u64.wrapping_mul(4u64));
							let t90 = lda_u32(t89, t85);
							let t91 = shr64(x2, 32u64 as u32);
							let t92: R<2> = lo(t91);
							let t93 = ceq_r(t90, t92);
							let mut t94 = Z4;
							let t95 = t85 & t93;
							let t96 = t85 & !t93;
							if any(&t95) {
								let t97 = ix_on(t95, t0);
								let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t97, 352);
								let t99 = ix_on(t95, t0);
								let t100 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t99, 352);
								let t101 = t100 + splat64(7u64.wrapping_mul(4u64));
								let t102 = lda_u32(t101, t95);
								let t103: R<2> = lo(t102);
								let t104 = t98 - cat_w(t103, Z2);
								t94 = bsl_w(t95, t104, t94);
							}
							if any(&t96) {
								let t105 = ix_on(t96, t0);
								let t106 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t105, 352);
								let t107 = t106 + splat64(6u64.wrapping_mul(4u64));
								let t108 = lda_u32(t107, t96);
								let t109 = ceq_r(t108, t27);
								let mut t110 = Z4;
								let t111 = t96 & t109;
								let t112 = t96 & !t109;
								{
									let t113 = splat64(0u64);
									t110 = bsl_w(t111, t113, t110);
								}
								if any(&t112) {
									let t114 = ix_on(t112, t0);
									let t115 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t114, 352);
									let t116 = t115 + splat64(8u64.wrapping_mul(4u64));
									let t117 = lda_u32(t116, t112);
									let t118 = shr64(x2, 32u64 as u32);
									let t119: R<2> = lo(t118);
									let t120 = ceq_r(t117, t119);
									let mut t121 = Z4;
									let t122 = t112 & t120;
									let t123 = t112 & !t120;
									if any(&t122) {
										let t124 = ix_on(t122, t0);
										let t125 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 352);
										let t126 = ix_on(t122, t0);
										let t127 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t126, 352);
										let t128 = t127 + splat64(9u64.wrapping_mul(4u64));
										let t129 = lda_u32(t128, t122);
										let t130: R<2> = lo(t129);
										let t131 = t125 - cat_w(t130, Z2);
										t121 = bsl_w(t122, t131, t121);
									}
									if any(&t123) {
										let t132 = ix_on(t123, t0);
										let t133 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t132, 352);
										let t134 = t133 + splat64(8u64.wrapping_mul(4u64));
										let t135 = lda_u32(t134, t123);
										let t136 = ceq_r(t135, t27);
										let mut t137 = Z4;
										let t138 = t123 & t136;
										let t139 = t123 & !t136;
										{
											let t140 = splat64(0u64);
											t137 = bsl_w(t138, t140, t137);
										}
										if any(&t139) {
											let t141 = ix_on(t139, t0);
											let t142 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t141, 352);
											let t143 = t142 + splat64(10u64.wrapping_mul(4u64));
											let t144 = lda_u32(t143, t139);
											let t145 = shr64(x2, 32u64 as u32);
											let t146: R<2> = lo(t145);
											let t147 = ceq_r(t144, t146);
											let mut t148 = Z4;
											let t149 = t139 & t147;
											let t150 = t139 & !t147;
											if any(&t149) {
												let t151 = ix_on(t149, t0);
												let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t151, 352);
												let t153 = ix_on(t149, t0);
												let t154 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t153, 352);
												let t155 = t154 + splat64(11u64.wrapping_mul(4u64));
												let t156 = lda_u32(t155, t149);
												let t157: R<2> = lo(t156);
												let t158 = t152 - cat_w(t157, Z2);
												t148 = bsl_w(t149, t158, t148);
											}
											if any(&t150) {
												let t159 = ix_on(t150, t0);
												let t160 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t159, 352);
												let t161 = t160 + splat64(10u64.wrapping_mul(4u64));
												let t162 = lda_u32(t161, t150);
												let t163 = ceq_r(t162, t27);
												let mut t164 = Z4;
												let t165 = t150 & t163;
												let t166 = t150 & !t163;
												{
													let t167 = splat64(0u64);
													t164 = bsl_w(t165, t167, t164);
												}
												if any(&t166) {
													let t168 = ix_on(t166, t0);
													let t169 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t168, 352);
													let t170 = t169 + splat64(12u64.wrapping_mul(4u64));
													let t171 = lda_u32(t170, t166);
													let t172 = shr64(x2, 32u64 as u32);
													let t173: R<2> = lo(t172);
													let t174 = ceq_r(t171, t173);
													let mut t175 = Z4;
													let t176 = t166 & t174;
													let t177 = t166 & !t174;
													if any(&t176) {
														let t178 = ix_on(t176, t0);
														let t179 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t178, 352);
														let t180 = ix_on(t176, t0);
														let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t180, 352);
														let t182 = t181 + splat64(13u64.wrapping_mul(4u64));
														let t183 = lda_u32(t182, t176);
														let t184: R<2> = lo(t183);
														let t185 = t179 - cat_w(t184, Z2);
														t175 = bsl_w(t176, t185, t175);
													}
													if any(&t177) {
														let t186 = ix_on(t177, t0);
														let t187 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t186, 352);
														let t188 = t187 + splat64(12u64.wrapping_mul(4u64));
														let t189 = lda_u32(t188, t177);
														let t190 = ceq_r(t189, t27);
														let mut t191 = Z4;
														let t192 = t177 & t190;
														let t193 = t177 & !t190;
														{
															let t194 = splat64(0u64);
															t191 = bsl_w(t192, t194, t191);
														}
														if any(&t193) {
															let t195 = ix_on(t193, t0);
															let t196 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t195, 352);
															let t197 = t196 + splat64(14u64.wrapping_mul(4u64));
															let t198 = lda_u32(t197, t193);
															let t199 = shr64(x2, 32u64 as u32);
															let t200: R<2> = lo(t199);
															let t201 = ceq_r(t198, t200);
															let mut t202 = Z4;
															let t203 = t193 & t201;
															let t204 = t193 & !t201;
															if any(&t203) {
																let t205 = ix_on(t203, t0);
																let t206 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t205, 352);
																let t207 = ix_on(t203, t0);
																let t208 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t207, 352);
																let t209 = t208 + splat64(15u64.wrapping_mul(4u64));
																let t210 = lda_u32(t209, t203);
																let t211: R<2> = lo(t210);
																let t212 = t206 - cat_w(t211, Z2);
																t202 = bsl_w(t203, t212, t202);
															}
															if any(&t204) {
																let t213 = ix_on(t204, t0);
																let t214 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t213, 352);
																let t215 = t214 + splat64(14u64.wrapping_mul(4u64));
																let t216 = lda_u32(t215, t204);
																let t217 = ceq_r(t216, t27);
																let mut t218 = Z4;
																let t219 = t204 & t217;
																let t220 = t204 & !t217;
																{
																	let t221 = splat64(0u64);
																	t218 = bsl_w(t219, t221, t218);
																}
																if any(&t220) {
																	let t222 = ix_on(t220, t0);
																	let t223 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t222, 352);
																	let t224 = t223 + splat64(16u64.wrapping_mul(4u64));
																	let t225 = lda_u32(t224, t220);
																	let t226 = shr64(x2, 32u64 as u32);
																	let t227: R<2> = lo(t226);
																	let t228 = ceq_r(t225, t227);
																	let mut t229 = Z4;
																	let t230 = t220 & t228;
																	let t231 = t220 & !t228;
																	if any(&t230) {
																		let t232 = ix_on(t230, t0);
																		let t233 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t232, 352);
																		let t234 = ix_on(t230, t0);
																		let t235 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t234, 352);
																		let t236 = t235 + splat64(17u64.wrapping_mul(4u64));
																		let t237 = lda_u32(t236, t230);
																		let t238: R<2> = lo(t237);
																		let t239 = t233 - cat_w(t238, Z2);
																		t229 = bsl_w(t230, t239, t229);
																	}
																	if any(&t231) {
																		let t240 = ix_on(t231, t0);
																		let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t240, 352);
																		let t242 = t241 + splat64(16u64.wrapping_mul(4u64));
																		let t243 = lda_u32(t242, t231);
																		let t244 = ceq_r(t243, t27);
																		let mut t245 = Z4;
																		let t246 = t231 & t244;
																		let t247 = t231 & !t244;
																		{
																			let t248 = splat64(0u64);
																			t245 = bsl_w(t246, t248, t245);
																		}
																		if any(&t247) {
																			let t249 = ix_on(t247, t0);
																			let t250 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t249, 352);
																			let t251 = t250 + splat64(18u64.wrapping_mul(4u64));
																			let t252 = lda_u32(t251, t247);
																			let t253 = shr64(x2, 32u64 as u32);
																			let t254: R<2> = lo(t253);
																			let t255 = ceq_r(t252, t254);
																			let mut t256 = Z4;
																			let t257 = t247 & t255;
																			let t258 = t247 & !t255;
																			if any(&t257) {
																				let t259 = ix_on(t257, t0);
																				let t260 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t259, 352);
																				let t261 = ix_on(t257, t0);
																				let t262 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t261, 352);
																				let t263 = t262 + splat64(19u64.wrapping_mul(4u64));
																				let t264 = lda_u32(t263, t257);
																				let t265: R<2> = lo(t264);
																				let t266 = t260 - cat_w(t265, Z2);
																				t256 = bsl_w(t257, t266, t256);
																			}
																			if any(&t258) {
																				let t267 = ix_on(t258, t0);
																				let t268 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t267, 352);
																				let t269 = t268 + splat64(18u64.wrapping_mul(4u64));
																				let t270 = lda_u32(t269, t258);
																				let t271 = ceq_r(t270, t27);
																				let mut t272 = Z4;
																				let t273 = t258 & t271;
																				let t274 = t258 & !t271;
																				{
																					let t275 = splat64(0u64);
																					t272 = bsl_w(t273, t275, t272);
																				}
																				if any(&t274) {
																					let t276 = ix_on(t274, t0);
																					let t277 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t276, 352);
																					let t278 = t277 + splat64(20u64.wrapping_mul(4u64));
																					let t279 = lda_u32(t278, t274);
																					let t280 = shr64(x2, 32u64 as u32);
																					let t281: R<2> = lo(t280);
																					let t282 = ceq_r(t279, t281);
																					let mut t283 = Z4;
																					let t284 = t274 & t282;
																					let t285 = t274 & !t282;
																					if any(&t284) {
																						let t286 = ix_on(t284, t0);
																						let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t286, 352);
																						let t288 = ix_on(t284, t0);
																						let t289 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t288, 352);
																						let t290 = t289 + splat64(21u64.wrapping_mul(4u64));
																						let t291 = lda_u32(t290, t284);
																						let t292: R<2> = lo(t291);
																						let t293 = t287 - cat_w(t292, Z2);
																						t283 = bsl_w(t284, t293, t283);
																					}
																					if any(&t285) {
																						let t294 = ix_on(t285, t0);
																						let t295 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t294, 352);
																						let t296 = t295 + splat64(20u64.wrapping_mul(4u64));
																						let t297 = lda_u32(t296, t285);
																						let t298 = ceq_r(t297, t27);
																						let mut t299 = Z4;
																						let t300 = t285 & t298;
																						let t301 = t285 & !t298;
																						{
																							let t302 = splat64(0u64);
																							t299 = bsl_w(t300, t302, t299);
																						}
																						if any(&t301) {
																							let t303 = ix_on(t301, t0);
																							let t304 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t303, 352);
																							let t305 = t304 + splat64(22u64.wrapping_mul(4u64));
																							let t306 = lda_u32(t305, t301);
																							let t307 = shr64(x2, 32u64 as u32);
																							let t308: R<2> = lo(t307);
																							let t309 = ceq_r(t306, t308);
																							let mut t310 = Z4;
																							let t311 = t301 & t309;
																							let t312 = t301 & !t309;
																							if any(&t311) {
																								let t313 = ix_on(t311, t0);
																								let t314 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t313, 352);
																								let t315 = ix_on(t311, t0);
																								let t316 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t315, 352);
																								let t317 = t316 + splat64(23u64.wrapping_mul(4u64));
																								let t318 = lda_u32(t317, t311);
																								let t319: R<2> = lo(t318);
																								let t320 = t314 - cat_w(t319, Z2);
																								t310 = bsl_w(t311, t320, t310);
																							}
																							if any(&t312) {
																								let t321 = ix_on(t312, t0);
																								let t322 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t321, 352);
																								let t323 = t322 + splat64(22u64.wrapping_mul(4u64));
																								let t324 = lda_u32(t323, t312);
																								let t325 = ceq_r(t324, t27);
																								let mut t326 = Z4;
																								let t327 = t312 & t325;
																								let t328 = t312 & !t325;
																								{
																									let t329 = splat64(0u64);
																									t326 = bsl_w(t327, t329, t326);
																								}
																								if any(&t328) {
																									let t330 = ix_on(t328, t0);
																									let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t330, 352);
																									let t332 = t331 + splat64(24u64.wrapping_mul(4u64));
																									let t333 = lda_u32(t332, t328);
																									let t334 = shr64(x2, 32u64 as u32);
																									let t335: R<2> = lo(t334);
																									let t336 = ceq_r(t333, t335);
																									let mut t337 = Z4;
																									let t338 = t328 & t336;
																									let t339 = t328 & !t336;
																									if any(&t338) {
																										let t340 = ix_on(t338, t0);
																										let t341 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t340, 352);
																										let t342 = ix_on(t338, t0);
																										let t343 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t342, 352);
																										let t344 = t343 + splat64(25u64.wrapping_mul(4u64));
																										let t345 = lda_u32(t344, t338);
																										let t346: R<2> = lo(t345);
																										let t347 = t341 - cat_w(t346, Z2);
																										t337 = bsl_w(t338, t347, t337);
																									}
																									if any(&t339) {
																										let t348 = ix_on(t339, t0);
																										let t349 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t348, 352);
																										let t350 = t349 + splat64(24u64.wrapping_mul(4u64));
																										let t351 = lda_u32(t350, t339);
																										let t352 = ceq_r(t351, t27);
																										let mut t353 = Z4;
																										let t354 = t339 & t352;
																										let t355 = t339 & !t352;
																										{
																											let t356 = splat64(0u64);
																											t353 = bsl_w(t354, t356, t353);
																										}
																										if any(&t355) {
																											let t357 = ix_on(t355, t0);
																											let t358 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t357, 352);
																											let t359 = t358 + splat64(26u64.wrapping_mul(4u64));
																											let t360 = lda_u32(t359, t355);
																											let t361 = shr64(x2, 32u64 as u32);
																											let t362: R<2> = lo(t361);
																											let t363 = ceq_r(t360, t362);
																											let mut t364 = Z4;
																											let t365 = t355 & t363;
																											let t366 = t355 & !t363;
																											if any(&t365) {
																												let t367 = ix_on(t365, t0);
																												let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t367, 352);
																												let t369 = ix_on(t365, t0);
																												let t370 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t369, 352);
																												let t371 = t370 + splat64(27u64.wrapping_mul(4u64));
																												let t372 = lda_u32(t371, t365);
																												let t373: R<2> = lo(t372);
																												let t374 = t368 - cat_w(t373, Z2);
																												t364 = bsl_w(t365, t374, t364);
																											}
																											if any(&t366) {
																												let t375 = ix_on(t366, t0);
																												let t376 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t375, 352);
																												let t377 = t376 + splat64(26u64.wrapping_mul(4u64));
																												let t378 = lda_u32(t377, t366);
																												let t379 = ceq_r(t378, t27);
																												let mut t380 = Z4;
																												let t381 = t366 & t379;
																												let t382 = t366 & !t379;
																												{
																													let t383 = splat64(0u64);
																													t380 = bsl_w(t381, t383, t380);
																												}
																												if any(&t382) {
																													let t384 = ix_on(t382, t0);
																													let t385 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t384, 352);
																													let t386 = t385 + splat64(28u64.wrapping_mul(4u64));
																													let t387 = lda_u32(t386, t382);
																													let t388 = shr64(x2, 32u64 as u32);
																													let t389: R<2> = lo(t388);
																													let t390 = ceq_r(t387, t389);
																													let mut t391 = Z4;
																													let t392 = t382 & t390;
																													let t393 = t382 & !t390;
																													if any(&t392) {
																														let t394 = ix_on(t392, t0);
																														let t395 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t394, 352);
																														let t396 = ix_on(t392, t0);
																														let t397 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t396, 352);
																														let t398 = t397 + splat64(29u64.wrapping_mul(4u64));
																														let t399 = lda_u32(t398, t392);
																														let t400: R<2> = lo(t399);
																														let t401 = t395 - cat_w(t400, Z2);
																														t391 = bsl_w(t392, t401, t391);
																													}
																													if any(&t393) {
																														let t402 = ix_on(t393, t0);
																														let t403 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t402, 352);
																														let t404 = t403 + splat64(28u64.wrapping_mul(4u64));
																														let t405 = lda_u32(t404, t393);
																														let t406 = ceq_r(t405, t27);
																														let mut t407 = Z4;
																														let t408 = t393 & t406;
																														let t409 = t393 & !t406;
																														{
																															let t410 = splat64(0u64);
																															t407 = bsl_w(t408, t410, t407);
																														}
																														if any(&t409) {
																															let t411 = ix_on(t409, t0);
																															let t412 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t411, 352);
																															let t413 = t412 + splat64(30u64.wrapping_mul(4u64));
																															let t414 = lda_u32(t413, t409);
																															let t415 = shr64(x2, 32u64 as u32);
																															let t416: R<2> = lo(t415);
																															let t417 = ceq_r(t414, t416);
																															let mut t418 = Z4;
																															let t419 = t409 & t417;
																															let t420 = t409 & !t417;
																															if any(&t419) {
																																let t421 = ix_on(t419, t0);
																																let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t421, 352);
																																let t423 = ix_on(t419, t0);
																																let t424 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t423, 352);
																																let t425 = t424 + splat64(31u64.wrapping_mul(4u64));
																																let t426 = lda_u32(t425, t419);
																																let t427: R<2> = lo(t426);
																																let t428 = t422 - cat_w(t427, Z2);
																																t418 = bsl_w(t419, t428, t418);
																															}
																															if any(&t420) {
																																let t429 = ix_on(t420, t0);
																																let t430 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t429, 352);
																																let t431 = t430 + splat64(30u64.wrapping_mul(4u64));
																																let t432 = lda_u32(t431, t420);
																																let t433 = ceq_r(t432, t27);
																																let mut t434 = Z4;
																																let t435 = t420 & t433;
																																let t436 = t420 & !t433;
																																{
																																	let t437 = splat64(0u64);
																																	t434 = bsl_w(t435, t437, t434);
																																}
																																if any(&t436) {
																																	let t438 = ix_on(t436, t0);
																																	let t439 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t438, 352);
																																	let t440 = t439 + splat64(32u64.wrapping_mul(4u64));
																																	let t441 = lda_u32(t440, t436);
																																	let t442 = shr64(x2, 32u64 as u32);
																																	let t443: R<2> = lo(t442);
																																	let t444 = ceq_r(t441, t443);
																																	let mut t445 = Z4;
																																	let t446 = t436 & t444;
																																	let t447 = t436 & !t444;
																																	if any(&t446) {
																																		let t448 = ix_on(t446, t0);
																																		let t449 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t448, 352);
																																		let t450 = ix_on(t446, t0);
																																		let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t450, 352);
																																		let t452 = t451 + splat64(33u64.wrapping_mul(4u64));
																																		let t453 = lda_u32(t452, t446);
																																		let t454: R<2> = lo(t453);
																																		let t455 = t449 - cat_w(t454, Z2);
																																		t445 = bsl_w(t446, t455, t445);
																																	}
																																	if any(&t447) {
																																		let t456 = ix_on(t447, t0);
																																		let t457 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t456, 352);
																																		let t458 = t457 + splat64(32u64.wrapping_mul(4u64));
																																		let t459 = lda_u32(t458, t447);
																																		let t460 = ceq_r(t459, t27);
																																		let mut t461 = Z4;
																																		let t462 = t447 & t460;
																																		let t463 = t447 & !t460;
																																		{
																																			let t464 = splat64(0u64);
																																			t461 = bsl_w(t462, t464, t461);
																																		}
																																		if any(&t463) {
																																			let t465 = ix_on(t463, t0);
																																			let t466 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t465, 352);
																																			let t467 = t466 + splat64(34u64.wrapping_mul(4u64));
																																			let t468 = lda_u32(t467, t463);
																																			let t469 = shr64(x2, 32u64 as u32);
																																			let t470: R<2> = lo(t469);
																																			let t471 = ceq_r(t468, t470);
																																			let mut t472 = Z4;
																																			let t473 = t463 & t471;
																																			let t474 = t463 & !t471;
																																			if any(&t473) {
																																				let t475 = ix_on(t473, t0);
																																				let t476 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t475, 352);
																																				let t477 = ix_on(t473, t0);
																																				let t478 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t477, 352);
																																				let t479 = t478 + splat64(35u64.wrapping_mul(4u64));
																																				let t480 = lda_u32(t479, t473);
																																				let t481: R<2> = lo(t480);
																																				let t482 = t476 - cat_w(t481, Z2);
																																				t472 = bsl_w(t473, t482, t472);
																																			}
																																			if any(&t474) {
																																				let t483 = ix_on(t474, t0);
																																				let t484 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t483, 352);
																																				let t485 = t484 + splat64(34u64.wrapping_mul(4u64));
																																				let t486 = lda_u32(t485, t474);
																																				let t487 = ceq_r(t486, t27);
																																				let mut t488 = Z4;
																																				let t489 = t474 & t487;
																																				let t490 = t474 & !t487;
																																				{
																																					let t491 = splat64(0u64);
																																					t488 = bsl_w(t489, t491, t488);
																																				}
																																				if any(&t490) {
																																					let t492 = ix_on(t490, t0);
																																					let t493 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t492, 352);
																																					let t494 = t493 + splat64(36u64.wrapping_mul(4u64));
																																					let t495 = lda_u32(t494, t490);
																																					let t496 = shr64(x2, 32u64 as u32);
																																					let t497: R<2> = lo(t496);
																																					let t498 = ceq_r(t495, t497);
																																					let mut t499 = Z4;
																																					let t500 = t490 & t498;
																																					let t501 = t490 & !t498;
																																					if any(&t500) {
																																						let t502 = ix_on(t500, t0);
																																						let t503 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t502, 352);
																																						let t504 = ix_on(t500, t0);
																																						let t505 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t504, 352);
																																						let t506 = t505 + splat64(37u64.wrapping_mul(4u64));
																																						let t507 = lda_u32(t506, t500);
																																						let t508: R<2> = lo(t507);
																																						let t509 = t503 - cat_w(t508, Z2);
																																						t499 = bsl_w(t500, t509, t499);
																																					}
																																					if any(&t501) {
																																						let t510 = ix_on(t501, t0);
																																						let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t510, 352);
																																						let t512 = t511 + splat64(36u64.wrapping_mul(4u64));
																																						let t513 = lda_u32(t512, t501);
																																						let t514 = ceq_r(t513, t27);
																																						let mut t515 = Z4;
																																						let t516 = t501 & t514;
																																						let t517 = t501 & !t514;
																																						{
																																							let t518 = splat64(0u64);
																																							t515 = bsl_w(t516, t518, t515);
																																						}
																																						if any(&t517) {
																																							let t519 = ix_on(t517, t0);
																																							let t520 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t519, 352);
																																							let t521 = t520 + splat64(38u64.wrapping_mul(4u64));
																																							let t522 = lda_u32(t521, t517);
																																							let t523 = shr64(x2, 32u64 as u32);
																																							let t524: R<2> = lo(t523);
																																							let t525 = ceq_r(t522, t524);
																																							let mut t526 = Z4;
																																							let t527 = t517 & t525;
																																							let t528 = t517 & !t525;
																																							if any(&t527) {
																																								let t529 = ix_on(t527, t0);
																																								let t530 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t529, 352);
																																								let t531 = ix_on(t527, t0);
																																								let t532 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t531, 352);
																																								let t533 = t532 + splat64(39u64.wrapping_mul(4u64));
																																								let t534 = lda_u32(t533, t527);
																																								let t535: R<2> = lo(t534);
																																								let t536 = t530 - cat_w(t535, Z2);
																																								t526 = bsl_w(t527, t536, t526);
																																							}
																																							if any(&t528) {
																																								let t537 = ix_on(t528, t0);
																																								let t538 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t537, 352);
																																								let t539 = t538 + splat64(38u64.wrapping_mul(4u64));
																																								let t540 = lda_u32(t539, t528);
																																								let t541 = ceq_r(t540, t27);
																																								let mut t542 = Z4;
																																								let t543 = t528 & t541;
																																								let t544 = t528 & !t541;
																																								{
																																									let t545 = splat64(0u64);
																																									t542 = bsl_w(t543, t545, t542);
																																								}
																																								{
																																									let t546 = splat64(0u64);
																																									t542 = bsl_w(t544, t546, t542);
																																								}
																																								t526 = bsl_w(t528, t542, t526);
																																							}
																																							t515 = bsl_w(t517, t526, t515);
																																						}
																																						t499 = bsl_w(t501, t515, t499);
																																					}
																																					t488 = bsl_w(t490, t499, t488);
																																				}
																																				t472 = bsl_w(t474, t488, t472);
																																			}
																																			t461 = bsl_w(t463, t472, t461);
																																		}
																																		t445 = bsl_w(t447, t461, t445);
																																	}
																																	t434 = bsl_w(t436, t445, t434);
																																}
																																t418 = bsl_w(t420, t434, t418);
																															}
																															t407 = bsl_w(t409, t418, t407);
																														}
																														t391 = bsl_w(t393, t407, t391);
																													}
																													t380 = bsl_w(t382, t391, t380);
																												}
																												t364 = bsl_w(t366, t380, t364);
																											}
																											t353 = bsl_w(t355, t364, t353);
																										}
																										t337 = bsl_w(t339, t353, t337);
																									}
																									t326 = bsl_w(t328, t337, t326);
																								}
																								t310 = bsl_w(t312, t326, t310);
																							}
																							t299 = bsl_w(t301, t310, t299);
																						}
																						t283 = bsl_w(t285, t299, t283);
																					}
																					t272 = bsl_w(t274, t283, t272);
																				}
																				t256 = bsl_w(t258, t272, t256);
																			}
																			t245 = bsl_w(t247, t256, t245);
																		}
																		t229 = bsl_w(t231, t245, t229);
																	}
																	t218 = bsl_w(t220, t229, t218);
																}
																t202 = bsl_w(t204, t218, t202);
															}
															t191 = bsl_w(t193, t202, t191);
														}
														t175 = bsl_w(t177, t191, t175);
													}
													t164 = bsl_w(t166, t175, t164);
												}
												t148 = bsl_w(t150, t164, t148);
											}
											t137 = bsl_w(t139, t148, t137);
										}
										t121 = bsl_w(t123, t137, t121);
									}
									t110 = bsl_w(t112, t121, t110);
								}
								t94 = bsl_w(t96, t110, t94);
							}
							t83 = bsl_w(t85, t94, t83);
						}
						t67 = bsl_w(t69, t83, t67);
					}
					t56 = bsl_w(t58, t67, t56);
				}
				t40 = bsl_w(t42, t56, t40);
			}
			t29 = bsl_w(t31, t40, t29);
		}
		t12 = bsl_w(t14, t29, t12);
	}
	let t547: R<2> = lo(x2);
	let t548: R<2> = lo(t547);
	res = t12 + cat_w(t548, Z2);
	return res;
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i72350347cc867eff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `room_of_room_of_items_inner`.
pub(super) unsafe fn i72545c02858bc15c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = ic9aa0cbc3045933c(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ic9aa0cbc3045933c(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `wave_head_settle_inner`.
pub(super) unsafe fn i727926549e0660c1(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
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
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x44: u32 = 0;
	let [mut x41, mut x42, mut x43, mut x45] = [Z2; 4];
	let [mut x46, mut x47] = [Z4; 2];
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
		let t16 = ld_u32(x37 as *const u8, t15, 1);
		let t17 = splat(1610612737u32);
		let t18 = cne_r(t16, t17);
		let t19 = live & t18;
		{
			live = live & !t19;
		}
		if any(&live) {
			x39 = (arg2 as *const u32).read_unaligned();
			x40 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			let t20 = splat64(x37 as usize as u64);
			let t21 = Z2;
			let t22 = i3440cf059c1b5924(l, lid0, live, t20, t1, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x37 as *const u8, t23, 1);
			let t25 = splat64(x33 as usize as u64);
			let t26 = splat(x39);
			x41 = i5ad524bd31389b49(l, lid0, live, t25, t24, t26);
			x42 = ieb6d55c18f642f8f(l, lid0, live, x33, x36, x37, t1, x39);
			x43 = iff30fdb0aa4d3936(l, lid0, live, x33, x36, x37, t1, x39, x40);
			let t27 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i3155d5f1660c1e67(l, lid0, live, arg1, t27, t28, 5u32, x40, 2u32);
			let t30 = splat(4294967295u32);
			let t31 = cne_r(x42, t30);
			let t32 = live & t31;
			if any(&t32) {
				x45 = i88e1b996a67ea61a(l, lid0, t32, t0.as_ptr(), x33, x34, x35, x36, t29.as_ptr(), x37, x38, t1, x41, x43, x39, x40);
				x46 = i5c55557f34a0c03a(l, lid0, t32, t0.as_ptr(), x33, x34, x35, x36, t29.as_ptr(), x37, x32, x41, x42);
				let t33 = splat(4u32);
				let t34 = t33 * x45;
				let t35 = splat(1u32);
				let t36 = t34 + t35;
				let t37 = t33 * t36;
				let t38 = splat(384u32);
				let t39 = t38 + t37;
				let t40 = ix_on(t32, t39);
				let t41 = ld_u32(x38 as *const u8, t40, 1);
				let t42 = sx64(t41);
				x47 = x46 + t42;
				let t43 = lt64s(x47, splat64(0i64 as u64));
				let t44 = t32 & t43;
				if any(&t44) {
					let t45: R<4>;
					let t46 = bits(&t44);
					if t46.count_ones() <= 2 {
						let mut t47 = [0u32; 16];
						let mut t48 = t46;
						while t48 != 0 {
							let j = t48.trailing_zeros() as usize;
							t48 &= t48 - 1;
							let t49 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t50: u64 = t49 as usize as u64;
							t47[j] = t50 as u32;
							t47[8 + j] = (t50 >> 32) as u32;
						}
						t45 = regs4(t47);
					} else {
						let t51 = if229e26828adcf7e(l, lid0, t44, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t45 = splat64(t51 as usize as u64);
					}
					i10913eb7e59903ec(l, lid0, t44, t45, arg5, 3u32);
					live = live & !t44;
				}
				let t52 = t32 & live;
				if any(&t52) {
					let t53: R<2> = lo(x46);
					let t54 = t33 * x45;
					let t55 = splat(2u32);
					let t56 = t54 + t55;
					let t57 = t33 * t56;
					let t58 = t38 + t57;
					let t59 = words2(t58);
					stj_u32(t52, t53, |j| (x38 as *mut u8).add(t59[j] as usize * 1));
					let t60 = eq64(x46, splat64(0i64 as u64));
					let t61 = eq64(x47, splat64(0i64 as u64));
					let t62: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t60[r])));
					let t63: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
					let t64 = ceq_r(t62, t63);
					let t65 = t52 & t64;
					{
						let t66: R<2>;
						let t67 = bits(&t65);
						if t67.count_ones() <= 2 {
							let mut t68 = [0u32; 8];
							let mut t69 = t67;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x37, x32.wrapping_add(j as u32), 3u32);
								t68[j] = t70;
							}
							t66 = regs2(t68);
						} else {
							let t71 = splat64(x37 as usize as u64);
							t66 = i3440cf059c1b5924(l, lid0, t65, t71, t1, t13);
						}
						let t72 = splat(1879048190u32);
						let t73 = words2(t66);
						stj_u32(t65, t72, |j| (x37 as *mut u8).add(t73[j] as usize * 1));
					}
				}
			}
			let t74 = live & !t31;
			if any(&t74) {
				let t75: R<2>;
				let t76 = bits(&t74);
				if t76.count_ones() <= 2 {
					let mut t77 = [0u32; 8];
					let mut t78 = t76;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x37, x32.wrapping_add(j as u32), 2u32);
						t77[j] = t79;
					}
					t75 = regs2(t77);
				} else {
					let t80 = splat64(x37 as usize as u64);
					let t81 = splat(2u32);
					t75 = i3440cf059c1b5924(l, lid0, t74, t80, t1, t81);
				}
				let t82 = ix_on(t74, t75);
				let t83 = ld_u32(x37 as *const u8, t82, 1);
				let t84 = splat(0i32 as u32);
				let t85: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t83[r]), vreinterpretq_s32_u32(t84[r]))));
				let t86 = t74 & t85;
				let mut t87: R<2> = t85;
				if any(&t86) {
					let t88: R<2>;
					let t89 = bits(&t86);
					if t89.count_ones() <= 2 {
						let mut t90 = [0u32; 8];
						let mut t91 = t89;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i76649c5a99dbdd2d(l, lid0, splat(u32::MAX), x33, x36, x37, x32.wrapping_add(j as u32), x39);
							t90[j] = vgetq_lane_u32::<0>(t92[0]);
						}
						t88 = regs2(t90);
					} else {
						t88 = i9765651bace89b26(l, lid0, t86, x33, x36, x37, t1, x39);
					}
					let t93 = cne_r(t88, t30);
					t87 = bsl_r(t86, t93, t87);
				}
				let t94 = t74 & t87;
				if any(&t94) {
					let t95 = splat(2147483647u32);
					let t96 = x43 & t95;
					let t97 = i88e1b996a67ea61a(l, lid0, t94, t0.as_ptr(), x33, x34, x35, x36, t29.as_ptr(), x37, x38, t1, x41, t96, x39, x40);
					let t98 = cne_r(t97, t30);
					let t99 = t94 & t98;
					{
						let t100: R<2>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 8];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x37, x32.wrapping_add(j as u32), 3u32);
								t102[j] = t104;
							}
							t100 = regs2(t102);
						} else {
							let t105 = splat64(x37 as usize as u64);
							t100 = i3440cf059c1b5924(l, lid0, t99, t105, t1, t13);
						}
						let t106 = splat(1879048191u32);
						let t107 = words2(t100);
						stj_u32(t99, t106, |j| (x37 as *mut u8).add(t107[j] as usize * 1));
					}
				}
			}
		}
	}
}

/// `state_owner`.
pub(super) unsafe fn i728f51335d5df68f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i8483f4b2d2507d56(l, lid0, t0, x0b, x0i, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = cge_r(x2, x4_44);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_48);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_52;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn i72d230f3e7f09f51(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i7df95056d5b092f0(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i7df95056d5b092f0(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `atom_is`.
pub(super) unsafe fn i731e201be16a0735(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = ia6171bf9a68eb3bc(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `fx_own`.
pub(super) unsafe fn i733c711fdad5643c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = splat(a0);
	let t4 = ceq_r(t2, t3);
	let t5 = t1 & t4;
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t6 = bsl_r(t7, t9, t6);
	}
	{
		t6 = bsl_r(t8, t0, t6);
	}
	res = t6;
	return res;
}

/// `refs_header_inner`.
pub(super) unsafe fn i733fb19a0b25684a(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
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
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t12, arg2.wrapping_add(0usize), 30u32);
	}
}

