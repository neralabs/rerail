//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_size_inner`.
pub(super) unsafe fn i2d669def2f11c9c0(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: u32 = 0;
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
		x34 = 0u32;
		x35 = 16u32;
		x36 = 0u32;
		let mut t12 = live;
		loop {
			let t13: R<2>;
			let t14 = bits(&t12);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 8];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x33);
					t15[j] = t17;
				}
				t13 = regs2(t15);
			} else {
				let t18 = ib088d4c63183690b(l, lid0, t12, x33);
				t13 = splat(t18);
			}
			let t19 = splat(x36);
			let t20 = clt_r(t19, t13);
			t12 = t12 & t20;
			if !any(&t12) { break; }
			let t21: R<2>;
			let t22 = bits(&t12);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 8];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x33, x36, 3u32);
					t23[j] = t25;
				}
				t21 = regs2(t23);
			} else {
				let t26 = i42df9b8a8d868343(l, lid0, t12, x33, x36, 3u32);
				t21 = splat(t26);
			}
			let t27 = ix_on(t12, t21);
			let t28 = ld_u32(x33 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(t28[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t30 = splat(6u32);
			let t31 = ceq_r(t29, t30);
			let t32 = t31 & t12;
			if any(&t32) {
				let t33 = x34;
				x34 = x34.wrapping_add(1u32);
			}
			let t34 = t12 & live;
			let t35 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		loop {
			if !(x35 < 2u32.wrapping_mul(x34)) { break; }
			x35 = x35.wrapping_mul(2u32);
		}
		let t36 = i6da19d5d55f35905(l, lid0, live, arg5, 4u32, 384u32.wrapping_add(16u32.wrapping_mul(x35)) as u64);
		if !(t36) {
			return;
		}
		x37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x37.wrapping_add(320usize) as *mut u32).write_unaligned(x35);
		x38 = 0u32;
		loop {
			if !(x38 < 4u32.wrapping_mul(x35)) { break; }
			(x37.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x38)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t37 = x38;
			x38 = x38.wrapping_add(1u32);
		}
	}
}

/// `ch_name`.
#[inline]
pub(super) unsafe fn i2d811dd0d40d6ed8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i2d899b1a706b6969(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id16c370a755246c8(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x2);
	let t0 = id16c370a755246c8(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t1 = clt_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x3, t2);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `wv_xany`.
pub(super) unsafe fn i2d8aa74777ea45ad(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t10, 256);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t12, 256);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t14, 256);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i3440cf059c1b5924(l, lid0, live, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, live);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x3);
			let t30 = words2(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = regs2(t31);
		} else {
			let t34 = splat(x2);
			t27 = i60fd7db60c238969(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35 = ceq_r(x4, t6);
		let t36 = live & t35;
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = icc47befa2b9f8aaf(l, lid0, live, x0b, x0i, x1, x3, x4);
			x6 = i19f7e5894b078bf6(l, lid0, live, t38.as_ptr() as *const u8, 0u32);
			let mut t39 = live;
			loop {
				let t40 = cne_r(x6, t6);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = id33e022a001d7be1(l, lid0, t39, x0b, x0i, x1, x3, x4, x6);
				let t42 = t39 & t41;
				{
					let t43 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t42, t43, res);
					live = live & !t42;
				}
				let t44 = t39 & live;
				x6 = i19f7e5894b078bf6(l, lid0, t44, t38.as_ptr() as *const u8, 0u32);
				t39 = t39 & live;
			}
			if any(&live) {
				let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t45, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i2df0dfb5482fd82d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = x3.wrapping_shr(3u32 as u32);
	x5 = i829c9aaab598ed12(l, lid0, live, x0, x1, x2, x4);
	x6 = x4.wrapping_mul(8u32);
	x7 = x3.wrapping_sub(x6);
	if ((x7) == (0u32)) {
		res = x5 as u32;
		return res;
	}
	let t0 = i3d6f3930dbcfe757(l, lid0, live, x0, x1, x2, 1u32);
	if ((t0) == (1u32)) {
		let t1 = i604081d78ad3b734(l, lid0, live, x0, x1, x2, 2u32, x6.wrapping_shr(10u32 as u32));
		x8 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x6 & 1023u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32)).0;
		x9 = (!0u64).wrapping_shr((7u32.wrapping_sub(x7).wrapping_mul(8u32) as u64) as u32) & (!255u64);
		x8 = x8 & x9;
		x10 = !x8;
		x11 = (!((x10 & 9187201950435737471u64).wrapping_add(9187201950435737471u64) | x10)) & 9259542123273814144u64;
		if ((((x11) & (x9))) == (0u64)) {
			x8 = (x8 & 71777214294589695u64).wrapping_add(x8.wrapping_shr(8u64 as u32) & 71777214294589695u64);
			x8 = (x8 & 281470681808895u64).wrapping_add(x8.wrapping_shr(16u64 as u32) & 281470681808895u64);
			x8 = (x8 & 4294967295u64).wrapping_add(x8.wrapping_shr(32u64 as u32));
			res = x5.wrapping_add(x8) as u32;
			return res;
		}
	}
	x12 = x5;
	x13 = x6.wrapping_add(1u32);
	loop {
		if !(x13 <= x3) { break; }
		let t2 = i3f505f35f6f2e1c1(l, lid0, live, x0, x1, x2, 1u32, x13);
		x12 = x12.wrapping_add(t2);
		let t3 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	res = x12 as u32;
	return res;
}

/// `rr_lang_name`.
pub(super) unsafe fn i2e3e7e94b9cf091a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z2;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1 = cgt_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7 = splat(4u32);
		let t8 = t7 * t6;
		let t9 = splat(x4);
		let t10 = t9 + t8;
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = bsl_r(t3, t12, t2);
	}
	{
		t2 = bsl_r(t4, t0, t2);
	}
	let t13 = splat(x5);
	x6_8 = t13 + t2;
	let t14 = splat(4u32);
	let t15 = t14 * x1;
	let t16 = splat(x4);
	let t17 = t16 + t15;
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = t20 + t19;
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 8];
	let t22 = words2(x6_8);
	let t23 = words2(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i2e43a9dac12849f1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x2 = ld_u32(x1b as *const u8, t1, 40);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 40);
	let t5 = clt_r(x2, t4);
	let t6 = ix_on(live, t2);
	let t7 = ld_u64(x0b as *const u8, t6, 40);
	let t8: R<2> = lo(x2);
	let t9 = t7 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = splat(123i32 as u32);
	let t12 = ceq_r(t10, t11);
	let t13 = t5 & t12;
	let t14 = live & t13;
	if any(&t14) {
		let t15 = splat(1u32);
		let t16 = x2 + t15;
		x3 = bsl_r(t14, t16, x3);
		x4 = bsl_r(t14, x3, x4);
		let mut t17 = t14;
		loop {
			let t18 = ix_on(t17, t2);
			let t19 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t18, 40);
			let t20 = clt_r(x4, t19);
			let t21 = ix_on(t17, t2);
			let t22 = ld_u64(x0b as *const u8, t21, 40);
			let t23: R<2> = lo(x4);
			let t24 = t22 + cat_w(t23, Z2);
			let t25 = lda_u8(t24, t17);
			let t26 = splat(125i32 as u32);
			let t27 = cne_r(t25, t26);
			let t28 = t20 & t27;
			t17 = t17 & t28;
			if !any(&t17) { break; }
			let t29 = bits(&t17);
			if t29.count_ones() <= 2 {
				let mut t30 = t29;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = words2(x4);
					let mut x4_j: u32 = t31[j];
					loop {
						let mut t32: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t32 {
							t32 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t32 { break; }
						let t33 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t34 = words2(x4);
					t34[j] = x4_j as u32;
					x4 = regs2(t34);
				}
				break;
			}
			let t35 = t17 & live;
			let t36 = x4;
			x4 = x4 - t35;
		}
		let t37 = ix_on(t14, t2);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 40);
		let t39 = clt_r(x4, t38);
		let mut t40 = Z2;
		let t41 = t14 & t39;
		let t42 = t14 & !t39;
		{
			let t43 = x4 + t15;
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, x4, t40);
		}
		x5 = bsl_r(t14, t40, x5);
	}
	let t44 = live & !t13;
	if any(&t44) {
		x3 = bsl_r(t44, x2, x3);
		let t45 = ix_on(t44, t2);
		let t46 = ld_u64(x0b as *const u8, t45, 40);
		let t47 = ix_on(t44, t2);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
		let t49: R<2>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = words4(t46);
			let t52 = words2(x2);
			let t53 = words2(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i7931f2f52c8e6078(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = regs2(t54);
		} else {
			t49 = i365c990c4cb435b6(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = bsl_r(t44, t49, x5);
		x4 = bsl_r(t44, t49, x4);
		let t57 = splat(4294967295u32);
		let t58 = ceq_r(x4, t57);
		let t59 = t44 & t58;
		{
			res = bsl_r(t59, t57, res);
			live = live & !t59;
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t2);
		let t61 = ld_u64(x0b as *const u8, t60, 40);
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words4(t61);
			let t65 = words2(x3);
			let t66 = words2(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = regs2(t67);
		} else {
			t62 = i3e28a35b8784092f(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		let t70 = words2(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t70[j] as usize * 40));
		let t71 = splat(4294967295u32);
		let t72 = ceq_r(x6, t71);
		let t73 = live & t72;
		{
			res = bsl_r(t73, t71, res);
			live = live & !t73;
		}
		if any(&live) {
			let t74 = splat(55296u32);
			let t75 = cge_r(x6, t74);
			let t76 = splat(56320u32);
			let t77 = clt_r(x6, t76);
			let t78 = t75 & t77;
			let t79 = splat(1u32);
			let t80 = x5 + t79;
			let t81 = ix_on(live, t2);
			let t82 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t81, 40);
			let t83 = clt_r(t80, t82);
			let t84 = t78 & t83;
			let t85 = ix_on(live, t2);
			let t86 = ld_u64(x0b as *const u8, t85, 40);
			let t87: R<2> = lo(x5);
			let t88 = t86 + cat_w(t87, Z2);
			let t89 = lda_u8(t88, live);
			let t90 = splat(92i32 as u32);
			let t91 = ceq_r(t89, t90);
			let t92 = t84 & t91;
			let t93 = ix_on(live, t2);
			let t94 = ld_u64(x0b as *const u8, t93, 40);
			let t95 = x5 + t79;
			let t96: R<2> = lo(t95);
			let t97 = t94 + cat_w(t96, Z2);
			let t98 = lda_u8(t97, live);
			let t99 = splat(117i32 as u32);
			let t100 = ceq_r(t98, t99);
			let t101 = t92 & t100;
			let t102 = live & t101;
			if any(&t102) {
				let t103 = ix_on(t102, t2);
				let t104 = ld_u64(x0b as *const u8, t103, 40);
				let t105 = splat(2u32);
				let t106 = x5 + t105;
				let t107 = ix_on(t102, t2);
				let t108 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t107, 40);
				let t109: R<2>;
				let t110 = bits(&t102);
				if t110.count_ones() <= 2 {
					let t111 = words4(t104);
					let t112 = words2(t106);
					let t113 = words2(t108);
					let mut t114 = [0u32; 8];
					let mut t115 = t110;
					while t115 != 0 {
						let j = t115.trailing_zeros() as usize;
						t115 &= t115 - 1;
						let t116 = i7931f2f52c8e6078(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], t113[j], 4u32);
						t114[j] = t116;
					}
					t109 = regs2(t114);
				} else {
					t109 = i365c990c4cb435b6(l, lid0, t102, t104, t106, t108, 4u32);
				}
				x7 = t109;
				let t117 = ceq_r(x7, t71);
				let mut t118 = Z2;
				let t119 = t102 & t117;
				let t120 = t102 & !t117;
				{
					t118 = bsl_r(t119, t71, t118);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t2);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123 = x5 + t105;
					let t124: R<2>;
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = words4(t122);
						let t127 = words2(t123);
						let t128 = words2(x7);
						let mut t129 = [0u32; 8];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = regs2(t129);
					} else {
						t124 = i3e28a35b8784092f(l, lid0, t120, t122, t123, x7);
					}
					t118 = bsl_r(t120, t124, t118);
				}
				x8 = t118;
				let t132 = cge_r(x8, t76);
				let t133 = splat(57344u32);
				let t134 = clt_r(x8, t133);
				let t135 = t132 & t134;
				let t136 = t102 & t135;
				if any(&t136) {
					let t137 = words2(t0);
					stj_u32(t136, x7, |j| (x1b as *mut u8).add(t137[j] as usize * 40));
					let t138 = x6 - t74;
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t140 = splat(65536u32);
					let t141 = t140 + t139;
					let t142 = x8 - t76;
					let t143 = t141 + t142;
					res = bsl_r(t136, t143, res);
					live = live & !t136;
				}
			}
			if any(&live) {
				let t144: R<2>;
				let t145 = bits(&live);
				if t145.count_ones() <= 2 {
					let t146 = words2(x6);
					let mut t147 = [0u32; 8];
					let mut t148 = t145;
					while t148 != 0 {
						let j = t148.trailing_zeros() as usize;
						t148 &= t148 - 1;
						let t149 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t146[j]);
						t147[j] = if t149 { u32::MAX } else { 0 };
					}
					t144 = regs2(t147);
				} else {
					t144 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t150 = Z2;
				let t151 = live & t144;
				let t152 = live & !t144;
				{
					t150 = bsl_r(t151, x6, t150);
				}
				{
					t150 = bsl_r(t152, t71, t150);
				}
				res = bsl_r(live, t150, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `consolidate_enc_items_inner`.
pub(super) unsafe fn i2e7aa30197061e7f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i14ca1be0d43e08f6(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i14ca1be0d43e08f6(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `unheld_one`.
pub(super) unsafe fn i2eab87f5345910eb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let [mut x8, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(x1);
	let t1 = iota(x2);
	let t2 = i81412ca773ad98ce(l, lid0, live, x0, t0, t1);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = splat(x1);
		let t7 = splat(x5);
		x8 = i2b13f9cbe198b186(l, lid0, live, x0, t6, t1, t7);
		let t8 = Z2;
		x9 = t8;
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = ib982d6185cf64269(l, lid0, live, x3);
			t9 = splat(t14);
		}
		x10 = t9;
		let mut t15 = live;
		let mut t16 = Z2;
		loop {
			let t17 = clt_r(x9, x10);
			t15 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t15[r], t16[r]), t17[r])));
			if !any(&t15) { break; }
			let t18 = x9 + x10;
			x11 = R(core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-1))));
			let t19: R<4>;
			let t20 = bits(&t15);
			if t20.count_ones() <= 2 {
				let t21 = words2(x11);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x3, t21[j], 0u32);
					let t25: u64 = t24 as u64;
					t22[j] = t25 as u32;
					t22[8 + j] = (t25 >> 32) as u32;
				}
				t19 = regs4(t22);
			} else {
				let t26 = splat64(x3 as usize as u64);
				t19 = i1c5ec8f209decd30(l, lid0, t15, t26, x11, t8);
			}
			x12 = t19;
			let t27 = eq64(x12, x8);
			let t28 = t15 & t27;
			if any(&t28) {
				let t29: R<2>;
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = words2(x11);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, t31[j]);
						t32[j] = t34 as u32;
					}
					t29 = regs2(t32);
				} else {
					let t35 = splat64(x3 as usize as u64);
					t29 = i3a9a1e2bf6fa96be(l, lid0, t28, t35, x11);
				}
				let t36 = splat(0i32 as u32);
				let t37: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t29[r]), vreinterpretq_s32_u32(t36[r]))));
				let t38 = t28 & t37;
				{
					res = bsl_r(t38, t8, res);
					live = live & !t38;
				}
				let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t16[r])));
				if any(&t39) {
					t16 = t16 | t39;
				}
			}
			let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t15[r], live[r]), t16[r])));
			if any(&t40) {
				let t41 = lt64s(x12, x8);
				let t42 = t40 & t41;
				{
					let t43 = splat(1u32);
					let t44 = x11 + t43;
					x9 = bsl_r(t42, t44, x9);
				}
				let t45 = t40 & !t41;
				{
					x10 = bsl_r(t45, x11, x10);
				}
			}
			t15 = t15 & live;
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t46 = splat(x1);
					let t47 = splat(x13);
					let t48 = i2b13f9cbe198b186(l, lid0, live, x0, t46, t1, t47);
					let t49 = bits(&live);
					if t49.count_ones() <= 2 {
						let t50 = words2(x7);
						let t51 = words4(t48);
						let mut t52 = t49;
						while t52 != 0 {
							let j = t52.trailing_zeros() as usize;
							t52 &= t52 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t50[j], x13, ((t51[8 + j] as u64) << 32 | t51[j] as u64) as i64);
						}
					} else {
						let t53 = splat64(x6 as usize as u64);
						let t54 = splat(x13);
						i7c9459bd73b0d288(l, lid0, live, t53, x7, t54, t48);
					}
					let t55 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t56 = splat64(x6 as usize as u64);
				let t57 = splat((-1i32) as u32);
				id3321d80cba5a060(l, lid0, live, t56, x7, t57);
			}
			let t58 = splat(1u32);
			res = bsl_r(live, t58, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_args`.
pub(super) unsafe fn i2ec92e1957a3dfd3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i9142ab85f1120b5d(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = t6 & t8;
		if !any(&t6) { break; }
		let mut t9 = Z2;
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words2(x7);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i129c2c408ae6394c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = regs2(t13);
		} else {
			let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
			let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i78558de92f6b1376(l, lid0, t6, t20, x7);
		}
		let t21 = !t10;
		let t22 = t6 & t21;
		if any(&t22) {
			t9 = t9 | t22;
		}
		let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t24, 200);
			let t26 = sx64(x3);
			let t27 = x6;
			x6 = x6 - t23;
			let t28 = sx64(t27);
			let t29 = cat_w(lo(x2), Z2);
			let t30 = cat_w(lo(x7), Z2);
			id582f21fe3a57aba(l, lid0, t23, x1b, x1i, 2u32, t25, t29, t26, (-1i32) as i64, t28, t30);
			let mut t31 = t23;
			loop {
				x8 = i37d41ecb52151c71(l, lid0, t31, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t32 = cne_r(x8, t7);
				let t33 = t31 & t32;
				{
					res = bsl_r(t33, x8, res);
					live = live & !t33;
				}
				t31 = t31 & live;
				if any(&t31) {
					let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t31 = t31 & t34;
				}
				if !any(&t31) { break; }
			}
		}
		let t35 = t6 & live;
		let t36: R<2>;
		let t37 = bits(&t35);
		if t37.count_ones() <= 2 {
			let t38 = words2(x4);
			let t39 = words2(x7);
			let mut t40 = [0u32; 8];
			let mut t41 = t37;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42 = i2d899b1a706b6969(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t38[j], t39[j]);
				t40[j] = vgetq_lane_u32::<0>(t42[0]);
			}
			t36 = regs2(t40);
		} else {
			let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
			let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
			let t45 = cat_w(lo(t43), lo(t44));
			let t46 = splat64(x0b as usize as u64) + t45;
			let t47 = cat_w(lo(t46), hi(t46));
			t36 = i61228f1b7dbd0f92(l, lid0, t35, t47, x4, x7);
		}
		x7 = bsl_r(t35, t36, x7);
		t6 = t6 & live;
	}
	if any(&live) {
		let t48 = splat(4294967295u32);
		res = bsl_r(live, t48, res);
		live = live & !live;
	}
	res
}

/// `ch_item_reads`.
pub(super) unsafe fn i2edbf01039f4435c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x5 = x4.wrapping_add(48u32);
	x6 = 0u32;
	x7 = (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x6 < x7) { break; }
		let mut t1: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x3;
		if t1 {
			t1 = ((x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i2f4392dda65280d4(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie527b10443531526(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `enc_sizes`.
pub(super) unsafe fn i2fa48f0af4ef86ad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 248] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(40usize) as *const u64).read_unaligned();
    let a4: i64 = (x0.wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned();
    let a5: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a6: i64 = (x0.wrapping_add(16usize) as *const i64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
	let mut x2 = [0u8; 248];
	let mut x3: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x4_0: u64 = 0;
	let mut x4_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 248] = [0u8; 248];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 88); }
	let mut t0: bool = a0 == 0u32;
	if !t0 {
		t0 = a1 == a2;
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut bool).write_unaligned(t0);
	let t1: i64;
	if ((a0) == (0u32)) {
		t1 = 0i64;
	} else {
		t1 = a1;
	}
	let t2 = i1c37e5db077bc1a4(l, lid0, live, a0, t1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u8, 64); }
	if ((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const bool).read_unaligned() {
		res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
		return res;
	}
	x3 = a0;
	let t3 = i15aca34bda10e412(l, lid0, live, x0.wrapping_add(56usize), x0.wrapping_add(40usize));
	x4_0 = (t3.as_ptr() as *const u64).read_unaligned();
	x4_8 = (t3.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = (a3 as i64).wrapping_shr(63i64 as u32) == a4;
	((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(!0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(64u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(0i64);
	let mut t4: bool = x4_8 == 0i64;
	if t4 {
		t4 = x5;
	}
	if t4 {
		let t5 = if225c84a66c80da6(l, lid0, live, x4_0);
		((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t5);
		let t6 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const u32).read_unaligned());
		((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(t6);
		((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(a3 as i64);
	}
	let t7 = if225c84a66c80da6(l, lid0, live, (a2 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(t7);
	let t8 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u64).write_unaligned(t8);
	let t9 = if225c84a66c80da6(l, lid0, live, x3 as u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(t9);
	let t10: u64;
	if ((a5) > (x1)) {
		t10 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t10 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u64).write_unaligned(t10);
	let t11: u64;
	if ((a5) > (x1)) {
		t11 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t11 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u64).write_unaligned(t11);
	x6 = x3.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
	let t12 = if225c84a66c80da6(l, lid0, live, (a6 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(t12);
	let t13 = if225c84a66c80da6(l, lid0, live, a7);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(7u32.wrapping_add(t13));
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u64).write_unaligned(a7.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
	let t14 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *const u32).read_unaligned());
	let t15 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u64).write_unaligned(t14.wrapping_add(t15));
	x7 = ((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *const u64).read_unaligned();
	let t16: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned())) < (x7)) {
		t16 = ((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned());
	} else {
		t16 = x7;
	}
	x7 = t16;
	let t17: u64;
	if ((((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned()) < (x7)) {
		t17 = ((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned();
	} else {
		t17 = x7;
	}
	x7 = t17;
	let t18: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned())) < (x7)) {
		t18 = ((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned());
	} else {
		t18 = x7;
	}
	x7 = t18;
	((x2.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u64).write_unaligned(x7);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
	return res;
}

/// `ow_hash`.
pub(super) unsafe fn i2fc08f689955d64e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(2611923443488327891u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 472);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i03ec347f477c009f(l, lid0, t0, x0b, x0i, x1, t7);
		let t9 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x4)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t8)))));
		x4 = bsl_w(t0, t9, x4);
		let t10 = t0 & live;
		let t11 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `i128_pick`.
pub(super) unsafe fn i2fdfe2698b436674(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32, x2: *const u8) -> [[u8; 16]; 8] {
    let a0: u64 = (x2 as *const u64).read_unaligned();
    let a1: i64 = (x2.wrapping_add(8usize) as *const i64).read_unaligned();
	let [mut x3_0, mut x3_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let mut t0 = Z4;
	let t1 = live & x0;
	let t2 = live & !x0;
	if any(&t1) {
		let t3 = iota(x1i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 16);
		t0 = bsl_w(t1, t5, t0);
	}
	{
		let t6 = splat64(a0);
		t0 = bsl_w(t2, t6, t0);
	}
	x3_0 = t0;
	let mut t7 = Z4;
	let t8 = live & x0;
	let t9 = live & !x0;
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t11, 16);
		t7 = bsl_w(t8, t12, t7);
	}
	{
		let t13 = splat64(a1 as u64);
		t7 = bsl_w(t9, t13, t7);
	}
	x3_8 = t7;
	let mut t14 = [[0u8; 16]; 8];
	let t15 = words4(x3_0);
	let t16 = words4(x3_8);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t15[8 + j] as u64) << 32 | t15[j] as u64); (t14[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_held_before`.
#[inline]
pub(super) unsafe fn i2fe6d6e82d0ca6d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<2>, x9: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x4 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x9, 2u32);
	res = i77907ba19d2a0faa(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x7, x8, t1);
	return res;
}

/// `probe_none`.
pub(super) unsafe fn i2ff62a0e910a8c7c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 352] {
	let mut x2 = [0u8; 352];
	let mut live = k;
	let mut res: [u8; 352] = [0u8; 352];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 176); }
	((x2.as_mut_ptr() as *const u8).wrapping_add(304usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(308usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(312usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(300usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(316usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(320usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(328usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(332usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(336usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(344usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(296usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(264usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(272usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(280usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(288usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 352]).read_unaligned();
	return res;
}

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i2ffb29e2befef728(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_clz64(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)))));
	let t1 = splat(64u32);
	res = t1 - t0;
	return res;
}

/// `ch_negates_own`.
pub(super) unsafe fn i302f4ba8dc7e3b32(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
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
	x4 = i11e4c49613bc6079(l, lid0, live, x0, x2, x3);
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
				t3 = i165aac099f28d54b(l, lid0, live, x0, x1, x2, x9, x4);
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

/// `k0_text`.
pub(super) unsafe fn i30b1449c4dfc3628(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i39548da37fca9810(l, lid0, live, t5, x1);
	res = cat_w(lo(t6), Z2);
	return res;
}

/// `order_seal_items_inner`.
pub(super) unsafe fn i30db4d1c3d2c382b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = iac3272720ea9cfde(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iac3272720ea9cfde(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i311a871372586d85(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t8 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t9 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i31424e9ecfab5fcc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 472);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 472);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12 = cne_r(t10, t11);
	let t13 = t9 | t12;
	let t14 = live & t13;
	{
		let t15 = splat64(0u64);
		res = bsl_w(t14, t15, res);
		live = live & !t14;
	}
	if any(&live) {
		let t16 = ix_on(live, t0);
		let t17 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t16, 472);
		let t18 = t17 + splat64(0u64.wrapping_mul(4u64));
		let t19 = lda_u32(t18, live);
		let t20 = x2 + splat64(16u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t22 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t23 = shr64(t22, 32u64 as u32);
		let t24: R<2> = lo(t23);
		let t25 = ceq_r(t19, t24);
		let mut t26 = Z4;
		let t27 = live & t25;
		let t28 = live & !t25;
		if any(&t27) {
			let t29 = ix_on(t27, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 472);
			let t31 = ix_on(t27, t0);
			let t32 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t31, 472);
			let t33 = t32 + splat64(1u64.wrapping_mul(4u64));
			let t34 = lda_u32(t33, t27);
			let t35: R<2> = lo(t34);
			let t36 = t30 - cat_w(t35, Z2);
			t26 = bsl_w(t27, t36, t26);
		}
		if any(&t28) {
			let t37 = ix_on(t28, t0);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t37, 472);
			let t39 = t38 + splat64(0u64.wrapping_mul(4u64));
			let t40 = lda_u32(t39, t28);
			let t41 = Z2;
			let t42 = ceq_r(t40, t41);
			let mut t43 = Z4;
			let t44 = t28 & t42;
			let t45 = t28 & !t42;
			{
				let t46 = splat64(0u64);
				t43 = bsl_w(t44, t46, t43);
			}
			if any(&t45) {
				let t47 = ix_on(t45, t0);
				let t48 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t47, 472);
				let t49 = t48 + splat64(2u64.wrapping_mul(4u64));
				let t50 = lda_u32(t49, t45);
				let t51 = x2 + splat64(16u64);
				let t52: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
				let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
				let t54 = shr64(t53, 32u64 as u32);
				let t55: R<2> = lo(t54);
				let t56 = ceq_r(t50, t55);
				let mut t57 = Z4;
				let t58 = t45 & t56;
				let t59 = t45 & !t56;
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t60, 472);
					let t62 = ix_on(t58, t0);
					let t63 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t62, 472);
					let t64 = t63 + splat64(3u64.wrapping_mul(4u64));
					let t65 = lda_u32(t64, t58);
					let t66: R<2> = lo(t65);
					let t67 = t61 - cat_w(t66, Z2);
					t57 = bsl_w(t58, t67, t57);
				}
				if any(&t59) {
					let t68 = ix_on(t59, t0);
					let t69 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t68, 472);
					let t70 = t69 + splat64(2u64.wrapping_mul(4u64));
					let t71 = lda_u32(t70, t59);
					let t72 = ceq_r(t71, t41);
					let mut t73 = Z4;
					let t74 = t59 & t72;
					let t75 = t59 & !t72;
					{
						let t76 = splat64(0u64);
						t73 = bsl_w(t74, t76, t73);
					}
					if any(&t75) {
						let t77 = ix_on(t75, t0);
						let t78 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t77, 472);
						let t79 = t78 + splat64(4u64.wrapping_mul(4u64));
						let t80 = lda_u32(t79, t75);
						let t81 = x2 + splat64(16u64);
						let t82: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
						let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
						let t84 = shr64(t83, 32u64 as u32);
						let t85: R<2> = lo(t84);
						let t86 = ceq_r(t80, t85);
						let mut t87 = Z4;
						let t88 = t75 & t86;
						let t89 = t75 & !t86;
						if any(&t88) {
							let t90 = ix_on(t88, t0);
							let t91 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t90, 472);
							let t92 = ix_on(t88, t0);
							let t93 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t92, 472);
							let t94 = t93 + splat64(5u64.wrapping_mul(4u64));
							let t95 = lda_u32(t94, t88);
							let t96: R<2> = lo(t95);
							let t97 = t91 - cat_w(t96, Z2);
							t87 = bsl_w(t88, t97, t87);
						}
						if any(&t89) {
							let t98 = ix_on(t89, t0);
							let t99 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t98, 472);
							let t100 = t99 + splat64(4u64.wrapping_mul(4u64));
							let t101 = lda_u32(t100, t89);
							let t102 = ceq_r(t101, t41);
							let mut t103 = Z4;
							let t104 = t89 & t102;
							let t105 = t89 & !t102;
							{
								let t106 = splat64(0u64);
								t103 = bsl_w(t104, t106, t103);
							}
							if any(&t105) {
								let t107 = ix_on(t105, t0);
								let t108 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t107, 472);
								let t109 = t108 + splat64(6u64.wrapping_mul(4u64));
								let t110 = lda_u32(t109, t105);
								let t111 = x2 + splat64(16u64);
								let t112: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
								let t113 = ldj_u64(|j| (t112[j] as *const u8) as *const u8);
								let t114 = shr64(t113, 32u64 as u32);
								let t115: R<2> = lo(t114);
								let t116 = ceq_r(t110, t115);
								let mut t117 = Z4;
								let t118 = t105 & t116;
								let t119 = t105 & !t116;
								if any(&t118) {
									let t120 = ix_on(t118, t0);
									let t121 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t120, 472);
									let t122 = ix_on(t118, t0);
									let t123 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t122, 472);
									let t124 = t123 + splat64(7u64.wrapping_mul(4u64));
									let t125 = lda_u32(t124, t118);
									let t126: R<2> = lo(t125);
									let t127 = t121 - cat_w(t126, Z2);
									t117 = bsl_w(t118, t127, t117);
								}
								if any(&t119) {
									let t128 = ix_on(t119, t0);
									let t129 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t128, 472);
									let t130 = t129 + splat64(6u64.wrapping_mul(4u64));
									let t131 = lda_u32(t130, t119);
									let t132 = ceq_r(t131, t41);
									let mut t133 = Z4;
									let t134 = t119 & t132;
									let t135 = t119 & !t132;
									{
										let t136 = splat64(0u64);
										t133 = bsl_w(t134, t136, t133);
									}
									if any(&t135) {
										let t137 = ix_on(t135, t0);
										let t138 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t137, 472);
										let t139 = t138 + splat64(8u64.wrapping_mul(4u64));
										let t140 = lda_u32(t139, t135);
										let t141 = x2 + splat64(16u64);
										let t142: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
										let t143 = ldj_u64(|j| (t142[j] as *const u8) as *const u8);
										let t144 = shr64(t143, 32u64 as u32);
										let t145: R<2> = lo(t144);
										let t146 = ceq_r(t140, t145);
										let mut t147 = Z4;
										let t148 = t135 & t146;
										let t149 = t135 & !t146;
										if any(&t148) {
											let t150 = ix_on(t148, t0);
											let t151 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t150, 472);
											let t152 = ix_on(t148, t0);
											let t153 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t152, 472);
											let t154 = t153 + splat64(9u64.wrapping_mul(4u64));
											let t155 = lda_u32(t154, t148);
											let t156: R<2> = lo(t155);
											let t157 = t151 - cat_w(t156, Z2);
											t147 = bsl_w(t148, t157, t147);
										}
										if any(&t149) {
											let t158 = ix_on(t149, t0);
											let t159 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t158, 472);
											let t160 = t159 + splat64(8u64.wrapping_mul(4u64));
											let t161 = lda_u32(t160, t149);
											let t162 = ceq_r(t161, t41);
											let mut t163 = Z4;
											let t164 = t149 & t162;
											let t165 = t149 & !t162;
											{
												let t166 = splat64(0u64);
												t163 = bsl_w(t164, t166, t163);
											}
											if any(&t165) {
												let t167 = ix_on(t165, t0);
												let t168 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t167, 472);
												let t169 = t168 + splat64(10u64.wrapping_mul(4u64));
												let t170 = lda_u32(t169, t165);
												let t171 = x2 + splat64(16u64);
												let t172: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
												let t173 = ldj_u64(|j| (t172[j] as *const u8) as *const u8);
												let t174 = shr64(t173, 32u64 as u32);
												let t175: R<2> = lo(t174);
												let t176 = ceq_r(t170, t175);
												let mut t177 = Z4;
												let t178 = t165 & t176;
												let t179 = t165 & !t176;
												if any(&t178) {
													let t180 = ix_on(t178, t0);
													let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t180, 472);
													let t182 = ix_on(t178, t0);
													let t183 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t182, 472);
													let t184 = t183 + splat64(11u64.wrapping_mul(4u64));
													let t185 = lda_u32(t184, t178);
													let t186: R<2> = lo(t185);
													let t187 = t181 - cat_w(t186, Z2);
													t177 = bsl_w(t178, t187, t177);
												}
												if any(&t179) {
													let t188 = ix_on(t179, t0);
													let t189 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t188, 472);
													let t190 = t189 + splat64(10u64.wrapping_mul(4u64));
													let t191 = lda_u32(t190, t179);
													let t192 = ceq_r(t191, t41);
													let mut t193 = Z4;
													let t194 = t179 & t192;
													let t195 = t179 & !t192;
													{
														let t196 = splat64(0u64);
														t193 = bsl_w(t194, t196, t193);
													}
													if any(&t195) {
														let t197 = ix_on(t195, t0);
														let t198 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t197, 472);
														let t199 = t198 + splat64(12u64.wrapping_mul(4u64));
														let t200 = lda_u32(t199, t195);
														let t201 = x2 + splat64(16u64);
														let t202: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
														let t203 = ldj_u64(|j| (t202[j] as *const u8) as *const u8);
														let t204 = shr64(t203, 32u64 as u32);
														let t205: R<2> = lo(t204);
														let t206 = ceq_r(t200, t205);
														let mut t207 = Z4;
														let t208 = t195 & t206;
														let t209 = t195 & !t206;
														if any(&t208) {
															let t210 = ix_on(t208, t0);
															let t211 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t210, 472);
															let t212 = ix_on(t208, t0);
															let t213 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t212, 472);
															let t214 = t213 + splat64(13u64.wrapping_mul(4u64));
															let t215 = lda_u32(t214, t208);
															let t216: R<2> = lo(t215);
															let t217 = t211 - cat_w(t216, Z2);
															t207 = bsl_w(t208, t217, t207);
														}
														if any(&t209) {
															let t218 = ix_on(t209, t0);
															let t219 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t218, 472);
															let t220 = t219 + splat64(12u64.wrapping_mul(4u64));
															let t221 = lda_u32(t220, t209);
															let t222 = ceq_r(t221, t41);
															let mut t223 = Z4;
															let t224 = t209 & t222;
															let t225 = t209 & !t222;
															{
																let t226 = splat64(0u64);
																t223 = bsl_w(t224, t226, t223);
															}
															if any(&t225) {
																let t227 = ix_on(t225, t0);
																let t228 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t227, 472);
																let t229 = t228 + splat64(14u64.wrapping_mul(4u64));
																let t230 = lda_u32(t229, t225);
																let t231 = x2 + splat64(16u64);
																let t232: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																let t233 = ldj_u64(|j| (t232[j] as *const u8) as *const u8);
																let t234 = shr64(t233, 32u64 as u32);
																let t235: R<2> = lo(t234);
																let t236 = ceq_r(t230, t235);
																let mut t237 = Z4;
																let t238 = t225 & t236;
																let t239 = t225 & !t236;
																if any(&t238) {
																	let t240 = ix_on(t238, t0);
																	let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t240, 472);
																	let t242 = ix_on(t238, t0);
																	let t243 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t242, 472);
																	let t244 = t243 + splat64(15u64.wrapping_mul(4u64));
																	let t245 = lda_u32(t244, t238);
																	let t246: R<2> = lo(t245);
																	let t247 = t241 - cat_w(t246, Z2);
																	t237 = bsl_w(t238, t247, t237);
																}
																if any(&t239) {
																	let t248 = ix_on(t239, t0);
																	let t249 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t248, 472);
																	let t250 = t249 + splat64(14u64.wrapping_mul(4u64));
																	let t251 = lda_u32(t250, t239);
																	let t252 = ceq_r(t251, t41);
																	let mut t253 = Z4;
																	let t254 = t239 & t252;
																	let t255 = t239 & !t252;
																	{
																		let t256 = splat64(0u64);
																		t253 = bsl_w(t254, t256, t253);
																	}
																	if any(&t255) {
																		let t257 = ix_on(t255, t0);
																		let t258 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t257, 472);
																		let t259 = t258 + splat64(16u64.wrapping_mul(4u64));
																		let t260 = lda_u32(t259, t255);
																		let t261 = x2 + splat64(16u64);
																		let t262: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																		let t263 = ldj_u64(|j| (t262[j] as *const u8) as *const u8);
																		let t264 = shr64(t263, 32u64 as u32);
																		let t265: R<2> = lo(t264);
																		let t266 = ceq_r(t260, t265);
																		let mut t267 = Z4;
																		let t268 = t255 & t266;
																		let t269 = t255 & !t266;
																		if any(&t268) {
																			let t270 = ix_on(t268, t0);
																			let t271 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t270, 472);
																			let t272 = ix_on(t268, t0);
																			let t273 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t272, 472);
																			let t274 = t273 + splat64(17u64.wrapping_mul(4u64));
																			let t275 = lda_u32(t274, t268);
																			let t276: R<2> = lo(t275);
																			let t277 = t271 - cat_w(t276, Z2);
																			t267 = bsl_w(t268, t277, t267);
																		}
																		if any(&t269) {
																			let t278 = ix_on(t269, t0);
																			let t279 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t278, 472);
																			let t280 = t279 + splat64(16u64.wrapping_mul(4u64));
																			let t281 = lda_u32(t280, t269);
																			let t282 = ceq_r(t281, t41);
																			let mut t283 = Z4;
																			let t284 = t269 & t282;
																			let t285 = t269 & !t282;
																			{
																				let t286 = splat64(0u64);
																				t283 = bsl_w(t284, t286, t283);
																			}
																			if any(&t285) {
																				let t287 = ix_on(t285, t0);
																				let t288 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t287, 472);
																				let t289 = t288 + splat64(18u64.wrapping_mul(4u64));
																				let t290 = lda_u32(t289, t285);
																				let t291 = x2 + splat64(16u64);
																				let t292: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																				let t293 = ldj_u64(|j| (t292[j] as *const u8) as *const u8);
																				let t294 = shr64(t293, 32u64 as u32);
																				let t295: R<2> = lo(t294);
																				let t296 = ceq_r(t290, t295);
																				let mut t297 = Z4;
																				let t298 = t285 & t296;
																				let t299 = t285 & !t296;
																				if any(&t298) {
																					let t300 = ix_on(t298, t0);
																					let t301 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t300, 472);
																					let t302 = ix_on(t298, t0);
																					let t303 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t302, 472);
																					let t304 = t303 + splat64(19u64.wrapping_mul(4u64));
																					let t305 = lda_u32(t304, t298);
																					let t306: R<2> = lo(t305);
																					let t307 = t301 - cat_w(t306, Z2);
																					t297 = bsl_w(t298, t307, t297);
																				}
																				if any(&t299) {
																					let t308 = ix_on(t299, t0);
																					let t309 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t308, 472);
																					let t310 = t309 + splat64(18u64.wrapping_mul(4u64));
																					let t311 = lda_u32(t310, t299);
																					let t312 = ceq_r(t311, t41);
																					let mut t313 = Z4;
																					let t314 = t299 & t312;
																					let t315 = t299 & !t312;
																					{
																						let t316 = splat64(0u64);
																						t313 = bsl_w(t314, t316, t313);
																					}
																					if any(&t315) {
																						let t317 = ix_on(t315, t0);
																						let t318 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t317, 472);
																						let t319 = t318 + splat64(20u64.wrapping_mul(4u64));
																						let t320 = lda_u32(t319, t315);
																						let t321 = x2 + splat64(16u64);
																						let t322: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																						let t323 = ldj_u64(|j| (t322[j] as *const u8) as *const u8);
																						let t324 = shr64(t323, 32u64 as u32);
																						let t325: R<2> = lo(t324);
																						let t326 = ceq_r(t320, t325);
																						let mut t327 = Z4;
																						let t328 = t315 & t326;
																						let t329 = t315 & !t326;
																						if any(&t328) {
																							let t330 = ix_on(t328, t0);
																							let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t330, 472);
																							let t332 = ix_on(t328, t0);
																							let t333 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t332, 472);
																							let t334 = t333 + splat64(21u64.wrapping_mul(4u64));
																							let t335 = lda_u32(t334, t328);
																							let t336: R<2> = lo(t335);
																							let t337 = t331 - cat_w(t336, Z2);
																							t327 = bsl_w(t328, t337, t327);
																						}
																						if any(&t329) {
																							let t338 = ix_on(t329, t0);
																							let t339 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t338, 472);
																							let t340 = t339 + splat64(20u64.wrapping_mul(4u64));
																							let t341 = lda_u32(t340, t329);
																							let t342 = ceq_r(t341, t41);
																							let mut t343 = Z4;
																							let t344 = t329 & t342;
																							let t345 = t329 & !t342;
																							{
																								let t346 = splat64(0u64);
																								t343 = bsl_w(t344, t346, t343);
																							}
																							if any(&t345) {
																								let t347 = ix_on(t345, t0);
																								let t348 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t347, 472);
																								let t349 = t348 + splat64(22u64.wrapping_mul(4u64));
																								let t350 = lda_u32(t349, t345);
																								let t351 = x2 + splat64(16u64);
																								let t352: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																								let t353 = ldj_u64(|j| (t352[j] as *const u8) as *const u8);
																								let t354 = shr64(t353, 32u64 as u32);
																								let t355: R<2> = lo(t354);
																								let t356 = ceq_r(t350, t355);
																								let mut t357 = Z4;
																								let t358 = t345 & t356;
																								let t359 = t345 & !t356;
																								if any(&t358) {
																									let t360 = ix_on(t358, t0);
																									let t361 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t360, 472);
																									let t362 = ix_on(t358, t0);
																									let t363 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t362, 472);
																									let t364 = t363 + splat64(23u64.wrapping_mul(4u64));
																									let t365 = lda_u32(t364, t358);
																									let t366: R<2> = lo(t365);
																									let t367 = t361 - cat_w(t366, Z2);
																									t357 = bsl_w(t358, t367, t357);
																								}
																								if any(&t359) {
																									let t368 = ix_on(t359, t0);
																									let t369 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t368, 472);
																									let t370 = t369 + splat64(22u64.wrapping_mul(4u64));
																									let t371 = lda_u32(t370, t359);
																									let t372 = ceq_r(t371, t41);
																									let mut t373 = Z4;
																									let t374 = t359 & t372;
																									let t375 = t359 & !t372;
																									{
																										let t376 = splat64(0u64);
																										t373 = bsl_w(t374, t376, t373);
																									}
																									if any(&t375) {
																										let t377 = ix_on(t375, t0);
																										let t378 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t377, 472);
																										let t379 = t378 + splat64(24u64.wrapping_mul(4u64));
																										let t380 = lda_u32(t379, t375);
																										let t381 = x2 + splat64(16u64);
																										let t382: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																										let t383 = ldj_u64(|j| (t382[j] as *const u8) as *const u8);
																										let t384 = shr64(t383, 32u64 as u32);
																										let t385: R<2> = lo(t384);
																										let t386 = ceq_r(t380, t385);
																										let mut t387 = Z4;
																										let t388 = t375 & t386;
																										let t389 = t375 & !t386;
																										if any(&t388) {
																											let t390 = ix_on(t388, t0);
																											let t391 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t390, 472);
																											let t392 = ix_on(t388, t0);
																											let t393 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t392, 472);
																											let t394 = t393 + splat64(25u64.wrapping_mul(4u64));
																											let t395 = lda_u32(t394, t388);
																											let t396: R<2> = lo(t395);
																											let t397 = t391 - cat_w(t396, Z2);
																											t387 = bsl_w(t388, t397, t387);
																										}
																										if any(&t389) {
																											let t398 = ix_on(t389, t0);
																											let t399 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t398, 472);
																											let t400 = t399 + splat64(24u64.wrapping_mul(4u64));
																											let t401 = lda_u32(t400, t389);
																											let t402 = ceq_r(t401, t41);
																											let mut t403 = Z4;
																											let t404 = t389 & t402;
																											let t405 = t389 & !t402;
																											{
																												let t406 = splat64(0u64);
																												t403 = bsl_w(t404, t406, t403);
																											}
																											if any(&t405) {
																												let t407 = ix_on(t405, t0);
																												let t408 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t407, 472);
																												let t409 = t408 + splat64(26u64.wrapping_mul(4u64));
																												let t410 = lda_u32(t409, t405);
																												let t411 = x2 + splat64(16u64);
																												let t412: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																												let t413 = ldj_u64(|j| (t412[j] as *const u8) as *const u8);
																												let t414 = shr64(t413, 32u64 as u32);
																												let t415: R<2> = lo(t414);
																												let t416 = ceq_r(t410, t415);
																												let mut t417 = Z4;
																												let t418 = t405 & t416;
																												let t419 = t405 & !t416;
																												if any(&t418) {
																													let t420 = ix_on(t418, t0);
																													let t421 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t420, 472);
																													let t422 = ix_on(t418, t0);
																													let t423 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t422, 472);
																													let t424 = t423 + splat64(27u64.wrapping_mul(4u64));
																													let t425 = lda_u32(t424, t418);
																													let t426: R<2> = lo(t425);
																													let t427 = t421 - cat_w(t426, Z2);
																													t417 = bsl_w(t418, t427, t417);
																												}
																												if any(&t419) {
																													let t428 = ix_on(t419, t0);
																													let t429 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t428, 472);
																													let t430 = t429 + splat64(26u64.wrapping_mul(4u64));
																													let t431 = lda_u32(t430, t419);
																													let t432 = ceq_r(t431, t41);
																													let mut t433 = Z4;
																													let t434 = t419 & t432;
																													let t435 = t419 & !t432;
																													{
																														let t436 = splat64(0u64);
																														t433 = bsl_w(t434, t436, t433);
																													}
																													if any(&t435) {
																														let t437 = ix_on(t435, t0);
																														let t438 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t437, 472);
																														let t439 = t438 + splat64(28u64.wrapping_mul(4u64));
																														let t440 = lda_u32(t439, t435);
																														let t441 = x2 + splat64(16u64);
																														let t442: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																														let t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
																														let t444 = shr64(t443, 32u64 as u32);
																														let t445: R<2> = lo(t444);
																														let t446 = ceq_r(t440, t445);
																														let mut t447 = Z4;
																														let t448 = t435 & t446;
																														let t449 = t435 & !t446;
																														if any(&t448) {
																															let t450 = ix_on(t448, t0);
																															let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t450, 472);
																															let t452 = ix_on(t448, t0);
																															let t453 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t452, 472);
																															let t454 = t453 + splat64(29u64.wrapping_mul(4u64));
																															let t455 = lda_u32(t454, t448);
																															let t456: R<2> = lo(t455);
																															let t457 = t451 - cat_w(t456, Z2);
																															t447 = bsl_w(t448, t457, t447);
																														}
																														if any(&t449) {
																															let t458 = ix_on(t449, t0);
																															let t459 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t458, 472);
																															let t460 = t459 + splat64(28u64.wrapping_mul(4u64));
																															let t461 = lda_u32(t460, t449);
																															let t462 = ceq_r(t461, t41);
																															let mut t463 = Z4;
																															let t464 = t449 & t462;
																															let t465 = t449 & !t462;
																															{
																																let t466 = splat64(0u64);
																																t463 = bsl_w(t464, t466, t463);
																															}
																															if any(&t465) {
																																let t467 = ix_on(t465, t0);
																																let t468 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t467, 472);
																																let t469 = t468 + splat64(30u64.wrapping_mul(4u64));
																																let t470 = lda_u32(t469, t465);
																																let t471 = x2 + splat64(16u64);
																																let t472: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																let t473 = ldj_u64(|j| (t472[j] as *const u8) as *const u8);
																																let t474 = shr64(t473, 32u64 as u32);
																																let t475: R<2> = lo(t474);
																																let t476 = ceq_r(t470, t475);
																																let mut t477 = Z4;
																																let t478 = t465 & t476;
																																let t479 = t465 & !t476;
																																if any(&t478) {
																																	let t480 = ix_on(t478, t0);
																																	let t481 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t480, 472);
																																	let t482 = ix_on(t478, t0);
																																	let t483 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t482, 472);
																																	let t484 = t483 + splat64(31u64.wrapping_mul(4u64));
																																	let t485 = lda_u32(t484, t478);
																																	let t486: R<2> = lo(t485);
																																	let t487 = t481 - cat_w(t486, Z2);
																																	t477 = bsl_w(t478, t487, t477);
																																}
																																if any(&t479) {
																																	let t488 = ix_on(t479, t0);
																																	let t489 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t488, 472);
																																	let t490 = t489 + splat64(30u64.wrapping_mul(4u64));
																																	let t491 = lda_u32(t490, t479);
																																	let t492 = ceq_r(t491, t41);
																																	let mut t493 = Z4;
																																	let t494 = t479 & t492;
																																	let t495 = t479 & !t492;
																																	{
																																		let t496 = splat64(0u64);
																																		t493 = bsl_w(t494, t496, t493);
																																	}
																																	if any(&t495) {
																																		let t497 = ix_on(t495, t0);
																																		let t498 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t497, 472);
																																		let t499 = t498 + splat64(32u64.wrapping_mul(4u64));
																																		let t500 = lda_u32(t499, t495);
																																		let t501 = x2 + splat64(16u64);
																																		let t502: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																		let t503 = ldj_u64(|j| (t502[j] as *const u8) as *const u8);
																																		let t504 = shr64(t503, 32u64 as u32);
																																		let t505: R<2> = lo(t504);
																																		let t506 = ceq_r(t500, t505);
																																		let mut t507 = Z4;
																																		let t508 = t495 & t506;
																																		let t509 = t495 & !t506;
																																		if any(&t508) {
																																			let t510 = ix_on(t508, t0);
																																			let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t510, 472);
																																			let t512 = ix_on(t508, t0);
																																			let t513 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t512, 472);
																																			let t514 = t513 + splat64(33u64.wrapping_mul(4u64));
																																			let t515 = lda_u32(t514, t508);
																																			let t516: R<2> = lo(t515);
																																			let t517 = t511 - cat_w(t516, Z2);
																																			t507 = bsl_w(t508, t517, t507);
																																		}
																																		if any(&t509) {
																																			let t518 = ix_on(t509, t0);
																																			let t519 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t518, 472);
																																			let t520 = t519 + splat64(32u64.wrapping_mul(4u64));
																																			let t521 = lda_u32(t520, t509);
																																			let t522 = ceq_r(t521, t41);
																																			let mut t523 = Z4;
																																			let t524 = t509 & t522;
																																			let t525 = t509 & !t522;
																																			{
																																				let t526 = splat64(0u64);
																																				t523 = bsl_w(t524, t526, t523);
																																			}
																																			if any(&t525) {
																																				let t527 = ix_on(t525, t0);
																																				let t528 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t527, 472);
																																				let t529 = t528 + splat64(34u64.wrapping_mul(4u64));
																																				let t530 = lda_u32(t529, t525);
																																				let t531 = x2 + splat64(16u64);
																																				let t532: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																				let t533 = ldj_u64(|j| (t532[j] as *const u8) as *const u8);
																																				let t534 = shr64(t533, 32u64 as u32);
																																				let t535: R<2> = lo(t534);
																																				let t536 = ceq_r(t530, t535);
																																				let mut t537 = Z4;
																																				let t538 = t525 & t536;
																																				let t539 = t525 & !t536;
																																				if any(&t538) {
																																					let t540 = ix_on(t538, t0);
																																					let t541 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t540, 472);
																																					let t542 = ix_on(t538, t0);
																																					let t543 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t542, 472);
																																					let t544 = t543 + splat64(35u64.wrapping_mul(4u64));
																																					let t545 = lda_u32(t544, t538);
																																					let t546: R<2> = lo(t545);
																																					let t547 = t541 - cat_w(t546, Z2);
																																					t537 = bsl_w(t538, t547, t537);
																																				}
																																				if any(&t539) {
																																					let t548 = ix_on(t539, t0);
																																					let t549 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t548, 472);
																																					let t550 = t549 + splat64(34u64.wrapping_mul(4u64));
																																					let t551 = lda_u32(t550, t539);
																																					let t552 = ceq_r(t551, t41);
																																					let mut t553 = Z4;
																																					let t554 = t539 & t552;
																																					let t555 = t539 & !t552;
																																					{
																																						let t556 = splat64(0u64);
																																						t553 = bsl_w(t554, t556, t553);
																																					}
																																					if any(&t555) {
																																						let t557 = ix_on(t555, t0);
																																						let t558 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t557, 472);
																																						let t559 = t558 + splat64(36u64.wrapping_mul(4u64));
																																						let t560 = lda_u32(t559, t555);
																																						let t561 = x2 + splat64(16u64);
																																						let t562: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																						let t563 = ldj_u64(|j| (t562[j] as *const u8) as *const u8);
																																						let t564 = shr64(t563, 32u64 as u32);
																																						let t565: R<2> = lo(t564);
																																						let t566 = ceq_r(t560, t565);
																																						let mut t567 = Z4;
																																						let t568 = t555 & t566;
																																						let t569 = t555 & !t566;
																																						if any(&t568) {
																																							let t570 = ix_on(t568, t0);
																																							let t571 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t570, 472);
																																							let t572 = ix_on(t568, t0);
																																							let t573 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t572, 472);
																																							let t574 = t573 + splat64(37u64.wrapping_mul(4u64));
																																							let t575 = lda_u32(t574, t568);
																																							let t576: R<2> = lo(t575);
																																							let t577 = t571 - cat_w(t576, Z2);
																																							t567 = bsl_w(t568, t577, t567);
																																						}
																																						if any(&t569) {
																																							let t578 = ix_on(t569, t0);
																																							let t579 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t578, 472);
																																							let t580 = t579 + splat64(36u64.wrapping_mul(4u64));
																																							let t581 = lda_u32(t580, t569);
																																							let t582 = ceq_r(t581, t41);
																																							let mut t583 = Z4;
																																							let t584 = t569 & t582;
																																							let t585 = t569 & !t582;
																																							{
																																								let t586 = splat64(0u64);
																																								t583 = bsl_w(t584, t586, t583);
																																							}
																																							if any(&t585) {
																																								let t587 = ix_on(t585, t0);
																																								let t588 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t587, 472);
																																								let t589 = t588 + splat64(38u64.wrapping_mul(4u64));
																																								let t590 = lda_u32(t589, t585);
																																								let t591 = x2 + splat64(16u64);
																																								let t592: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																								let t593 = ldj_u64(|j| (t592[j] as *const u8) as *const u8);
																																								let t594 = shr64(t593, 32u64 as u32);
																																								let t595: R<2> = lo(t594);
																																								let t596 = ceq_r(t590, t595);
																																								let mut t597 = Z4;
																																								let t598 = t585 & t596;
																																								let t599 = t585 & !t596;
																																								if any(&t598) {
																																									let t600 = ix_on(t598, t0);
																																									let t601 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t600, 472);
																																									let t602 = ix_on(t598, t0);
																																									let t603 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t602, 472);
																																									let t604 = t603 + splat64(39u64.wrapping_mul(4u64));
																																									let t605 = lda_u32(t604, t598);
																																									let t606: R<2> = lo(t605);
																																									let t607 = t601 - cat_w(t606, Z2);
																																									t597 = bsl_w(t598, t607, t597);
																																								}
																																								if any(&t599) {
																																									let t608 = ix_on(t599, t0);
																																									let t609 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t608, 472);
																																									let t610 = t609 + splat64(38u64.wrapping_mul(4u64));
																																									let t611 = lda_u32(t610, t599);
																																									let t612 = ceq_r(t611, t41);
																																									let mut t613 = Z4;
																																									let t614 = t599 & t612;
																																									let t615 = t599 & !t612;
																																									{
																																										let t616 = splat64(0u64);
																																										t613 = bsl_w(t614, t616, t613);
																																									}
																																									{
																																										let t617 = splat64(0u64);
																																										t613 = bsl_w(t615, t617, t613);
																																									}
																																									t597 = bsl_w(t599, t613, t597);
																																								}
																																								t583 = bsl_w(t585, t597, t583);
																																							}
																																							t567 = bsl_w(t569, t583, t567);
																																						}
																																						t553 = bsl_w(t555, t567, t553);
																																					}
																																					t537 = bsl_w(t539, t553, t537);
																																				}
																																				t523 = bsl_w(t525, t537, t523);
																																			}
																																			t507 = bsl_w(t509, t523, t507);
																																		}
																																		t493 = bsl_w(t495, t507, t493);
																																	}
																																	t477 = bsl_w(t479, t493, t477);
																																}
																																t463 = bsl_w(t465, t477, t463);
																															}
																															t447 = bsl_w(t449, t463, t447);
																														}
																														t433 = bsl_w(t435, t447, t433);
																													}
																													t417 = bsl_w(t419, t433, t417);
																												}
																												t403 = bsl_w(t405, t417, t403);
																											}
																											t387 = bsl_w(t389, t403, t387);
																										}
																										t373 = bsl_w(t375, t387, t373);
																									}
																									t357 = bsl_w(t359, t373, t357);
																								}
																								t343 = bsl_w(t345, t357, t343);
																							}
																							t327 = bsl_w(t329, t343, t327);
																						}
																						t313 = bsl_w(t315, t327, t313);
																					}
																					t297 = bsl_w(t299, t313, t297);
																				}
																				t283 = bsl_w(t285, t297, t283);
																			}
																			t267 = bsl_w(t269, t283, t267);
																		}
																		t253 = bsl_w(t255, t267, t253);
																	}
																	t237 = bsl_w(t239, t253, t237);
																}
																t223 = bsl_w(t225, t237, t223);
															}
															t207 = bsl_w(t209, t223, t207);
														}
														t193 = bsl_w(t195, t207, t193);
													}
													t177 = bsl_w(t179, t193, t177);
												}
												t163 = bsl_w(t165, t177, t163);
											}
											t147 = bsl_w(t149, t163, t147);
										}
										t133 = bsl_w(t135, t147, t133);
									}
									t117 = bsl_w(t119, t133, t117);
								}
								t103 = bsl_w(t105, t117, t103);
							}
							t87 = bsl_w(t89, t103, t87);
						}
						t73 = bsl_w(t75, t87, t73);
					}
					t57 = bsl_w(t59, t73, t57);
				}
				t43 = bsl_w(t45, t57, t43);
			}
			t26 = bsl_w(t28, t43, t26);
		}
		let t618 = x2 + splat64(16u64);
		let t619: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t620 = ldj_u64(|j| (t619[j] as *const u8) as *const u8);
		let t621: R<2> = lo(t620);
		let t622: R<2> = lo(t621);
		let t623 = t26 + cat_w(t622, Z2);
		let t624 = t623 + splat64(320u64);
		res = bsl_w(live, t624, res);
		live = live & !live;
	}
	res
}

/// `fx_of`.
pub(super) unsafe fn i3155d5f1660c1e67(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> [u8; 48] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `wave_join_write_inner`.
pub(super) unsafe fn i3188fe44eac30a49(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z2; 2];
	let mut x39 = Z4;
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
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i3440cf059c1b5924(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x35[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t17 = splat(2u32);
		let t18 = cne_r(t16, t17);
		let t19 = live & t18;
		{
			live = live & !t19;
		}
		if any(&live) {
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = i6e2333e4d98b90e2(l, lid0, live, x33, t20, x34, x32, x36, 2u32);
			let t21 = splat(4294967295u32);
			let t22 = ceq_r(x37, t21);
			let t23 = live & t22;
			{
				live = live & !t23;
			}
			if any(&live) {
				let t24 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i3155d5f1660c1e67(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = ifeb5f9410ca8fe92(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z4;
				let t29 = live & t27;
				let t30 = live & !t27;
				if any(&t29) {
					let t31: R<4>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = regs4(t33);
					} else {
						let t37 = if229e26828adcf7e(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = bsl_w(t29, t31, t28);
				}
				if any(&t30) {
					let t38: R<4>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = regs4(t40);
					} else {
						let t44 = if229e26828adcf7e(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = bsl_w(t30, t38, t28);
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51 = x35 & t50;
				let t52 = i53d34ed800d7d3b9(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 2u32, x39, t51);
			}
		}
	}
}

