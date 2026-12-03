//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_place_inner`.
pub(super) unsafe fn i747b531ad0b1cfac(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x33 = [[0u8; 200]; 8];
	let mut x41 = [[0u8; 136]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let [mut x34, mut x35, mut x36] = [Z2; 3];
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
		x35 = splat(4294967295u32);
		let t12 = t0.as_ptr();
		let t13 = x33.as_mut_ptr() as *const u8;
		x36 = i4fe95573ab0ad8bd(l, lid0, live, t12, arg1, arg2, t1, t13, 0u32, &mut x34);
		x37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i37de4d65f9a48ba9(l, lid0, live, t0.as_ptr(), arg2);
		x39 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x40 = i6416d751ff0676a5(l, lid0, live, x38);
		let t14 = words2(live);
		for j in 0..8 { if t14[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t15 = words2(live);
		for j in 0..8 { if t15[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t16 = Z2;
		let t17 = iota(0u32);
		let t18 = words2(t17);
		stj_u32(live, t16, |j| ((x41.as_mut_ptr() as *const u8) as *mut u8).add(t18[j] as usize * 136));
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t20 = words2(t17);
		stj_u32(live, t16, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 136));
		let t21 = words2(live);
		for j in 0..8 { if t21[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t22 = splat64(0u64);
		let t23 = words2(t17);
		stj_u64(live, t22, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t25 = words2(t17);
		stj_u8(live, t24, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t25[j] as usize * 136));
		let t26 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t27 = words2(t17);
		stj_u32(live, t26, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t27[j] as usize * 136));
		x42 = 0u32;
		loop {
			if !(x42 < 8u32) { break; }
			let t28 = ia4ac07dfdbc72a06(l, lid0, live, x40);
			let t29: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t30 = (x37 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28) as usize) * 1);
				t29 = R(core::array::from_fn(|r| vld1q_u32((t30 as *const u32).add(4 * r))));
			} else {
				let mut t31 = Z2;
				if ((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t32 = (x37 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28) as usize) * 1);
					let t33 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t31 = ldj_u32(|j| t32.add(j * t33) as *const u8);
				} else {
					let t34: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t35 = ix_on(live, t34);
					t31 = ld_u32(x37 as *const u8, t35, 1);
				}
				t29 = t31;
			}
			let t36 = words2(t17);
			stj_u32(live, t29, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x42 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t36[j] as usize * 136));
			let t37: u32 = (arg1.wrapping_add((4u32.wrapping_add(x42) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), t37);
			let t39 = splat64(t38 as usize as u64);
			let t40 = words2(t17);
			stj_u64(live, t39, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x42 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t40[j] as usize * 136));
			let t41 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		let t42 = x33.as_mut_ptr() as *const u8;
		let t43 = x41.as_mut_ptr() as *const u8;
		let t44 = i9ed52cf837585469(l, lid0, live, t42, 0u32, t43, 0u32, x36, &mut x35);
	}
}

/// `wave_filter_count_inner`.
pub(super) unsafe fn i74968c7ba79f3f92(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let [mut x35, mut x37] = [Z2; 2];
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
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i6e2333e4d98b90e2(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 5u32);
		let t13 = splat(4294967295u32);
		let t14 = ceq_r(x35, t13);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i3155d5f1660c1e67(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z2;
			x37 = i640b85936849fe70(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 5u32, t23, t24);
			let t25 = splat(1342177280u32);
			let t26 = t25 | x37;
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i3440cf059c1b5924(l, lid0, live, t27, t1, t28);
			let t30 = words2(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `wv_map_holds`.
pub(super) unsafe fn i74badd7a46878bd3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: *const u8, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(8u32);
		let t9 = t8 * x7;
		let t10 = t9 + t5;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = splat(448u32);
		let t14 = t13 + t12;
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<2>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23 = t8 * x7;
		let t24 = t23 + t2;
		let t25 = t11 * t24;
		let t26 = t13 + t25;
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30 = clt_r(t29, x6);
			t28 = t28 & t30;
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i2ba5fd86a8cd499b(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t34 = ne64(t32, (*x5)[t33]);
			let t35 = t28 & t34;
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			let t37 = t28 & live;
			let t38 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = t28 & live;
		}
		let t39 = t7 & live;
		if any(&t39) {
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t39, t40, res);
			live = live & !t39;
		}
	}
	if any(&live) {
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x3);
			let mut t44 = [0u32; 16];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, x2, t43[j]);
				let t47: u64 = t46 as usize as u64;
				t44[j] = t47 as u32;
				t44[8 + j] = (t47 >> 32) as u32;
			}
			t41 = regs4(t44);
		} else {
			t41 = i74c98d6871be6a1d(l, lid0, live, x0, x2, x3);
		}
		x12 = t41;
		let t48 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x13);
			let t51 = clt_r(t50, x6);
			t49 = t49 & t51;
			if !any(&t49) { break; }
			let t52: R<4>;
			let t53 = bits(&t49);
			if t53.count_ones() <= 2 {
				let t54 = words4(x12);
				let t55 = words2(x7);
				let mut t56 = [0u32; 16];
				let mut t57 = t53;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x13);
					let t59: u64 = t58 as u64;
					t56[j] = t59 as u32;
					t56[8 + j] = (t59 >> 32) as u32;
				}
				t52 = regs4(t56);
			} else {
				let t60 = splat(x13);
				t52 = i1c5ec8f209decd30(l, lid0, t49, x12, x7, t60);
			}
			let t61 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t62 = ne64(t52, (*x5)[t61]);
			let t63 = t49 & t62;
			{
				let t64 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t63, t64, res);
				live = live & !t63;
			}
			let t65 = t49 & live;
			let t66 = x13;
			x13 = x13.wrapping_add(1u32);
			t49 = t49 & live;
		}
		if any(&live) {
			let t67 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t67, res);
			live = live & !live;
		}
	}
	res
}

/// `fx_runs`.
pub(super) unsafe fn i74c98d6871be6a1d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1 = t0 + x2;
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z2;
	let t5 = words2(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i81357dfff88ca4fe(l, lid0, live, x0, t4);
	return res;
}

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `consolidate_enc_inner`.
pub(super) unsafe fn i74debe0301526ad3(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ia683930e0f316f52(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		id042f4d26340a7d5(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `semi_key`.
pub(super) unsafe fn i74e13052b4ccdd55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = i5de406471fb348be(l, lid0, live, x0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i5de406471fb348be(l, lid0, live, x0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `wave_retract_write_items_inner`.
pub(super) unsafe fn i756d1a4289e4d4b6(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i1d9965b2a397dc82(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i1d9965b2a397dc82(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `chains_names_items_inner`.
pub(super) unsafe fn i75c0917a691a9ece(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = ia0b8f5a32b182d4a(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia0b8f5a32b182d4a(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `merge_sort_inner`.
pub(super) unsafe fn i75f0a6515c37eacb(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x34_16 = Z2;
	let mut x34_0 = Z4;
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
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t14);
		let t22 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t21, 208);
		let t23 = i0e803e4e02e5bcfa(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t22, x32);
		let t24 = splat(4u32);
		let t25 = t24 * t23;
		let t26 = x34_16 + t25;
		let t27: R<2> = lo(t26);
		let t28 = x34_0 + cat_w(t27, Z2);
		sta_u32(t28, live, t1);
	}
}

/// `wv_end_rel`.
pub(super) unsafe fn i76649c5a99dbdd2d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = ic9e63fa5ddec24e2(l, lid0, live, x0, x5);
	let t2: R<2>;
	if ((t1) == (0u32)) {
		t2 = splat(4294967295u32);
	} else {
		let t3 = ice037572c33bfb1c(l, lid0, live, x0, x5, x4);
		let t4 = i363b06b5ed58c25c(l, lid0, live, x0, t3);
		t2 = i2b9699e1792e407b(l, lid0, live, x1, t4);
	}
	res = t2;
	return res;
}

/// `ix_entry`.
#[inline]
pub(super) unsafe fn i7742afe5b101574c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `wv_held_at`.
pub(super) unsafe fn i77907ba19d2a0faa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11 = [[0u8; 352]; 8];
	let mut x14: u32 = 0;
	let [mut x10, mut x12, mut x13] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = icbe997ebadc373c4(l, lid0, live, t0, x8);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x9, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, t1, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = i98c97be9e2613045(l, lid0, live, x0, x9);
		let t5 = words2(live);
		for j in 0..8 { if t5[j] != 0 { core::ptr::copy(((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
		let t6 = splat(2u32);
		let t7 = clt_r(x10, t6);
		let mut t8 = Z2;
		let t9 = live & t7;
		let t10 = live & !t7;
		{
			t8 = bsl_r(t9, x10, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = iota(0u32);
		let t12 = words2(t11);
		stj_u32(live, t8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t12[j] as usize * 352));
		let t13 = splat64(1u64.wrapping_shl(4u64 as u32));
		let t14 = words2(t11);
		stj_u64(live, t13, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t14[j] as usize * 352));
		let t15 = Z2;
		let t16 = cgt_r(x10, t15);
		let t17 = live & t16;
		if any(&t17) {
			let t18 = iota(x7);
			let t19 = i0961616a02e150d0(l, lid0, t17, x0, x1, x2, x3, x4, x5, x6, t18, x8, 0u32);
			let t20 = words2(t11);
			stj_u64(t17, t19, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t20[j] as usize * 352));
		}
		let t21 = splat(1u32);
		let t22 = cgt_r(x10, t21);
		let t23 = live & t22;
		if any(&t23) {
			let t24 = iota(x7);
			let t25 = i0961616a02e150d0(l, lid0, t23, x0, x1, x2, x3, x4, x5, x6, t24, x8, 1u32);
			let t26 = words2(t11);
			stj_u64(t23, t25, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(272u64 as usize) as *mut u8).add(t26[j] as usize * 352));
		}
		x12 = i19f7e5894b078bf6(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
		let mut t27 = live;
		loop {
			let t28 = cne_r(x12, t1);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			x13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x14 = 2u32;
			let mut t29 = t27;
			loop {
				let t30 = splat(x14);
				let t31 = clt_r(t30, x10);
				let t32 = t31 & x13;
				t29 = t29 & t32;
				if !any(&t29) { break; }
				let t33 = splat(x14);
				let t34 = i2b13f9cbe198b186(l, lid0, t29, x0, x9, x12, t33);
				let t35 = iota(x7);
				let t36 = i0961616a02e150d0(l, lid0, t29, x0, x1, x2, x3, x4, x5, x6, t35, x8, x14);
				let t37 = eq64(t34, t36);
				x13 = bsl_r(t29, t37, x13);
				let t38 = t29 & live;
				let t39 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t40 = t27 & x13;
			{
				res = bsl_r(t40, x12, res);
				live = live & !t40;
			}
			let t41 = t27 & live;
			x12 = i19f7e5894b078bf6(l, lid0, t41, x11.as_mut_ptr() as *const u8, 0u32);
			t27 = t27 & live;
		}
		if any(&live) {
			res = bsl_r(live, t1, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_place`.
pub(super) unsafe fn i77a37cc8c881b22a(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u64) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 80u32, 8u32);
	x4 = i0770a6795668aa05(l, lid0, splat(u32::MAX), x0, 48u32);
	x5 = (x2 as u32) & x4;
	loop {
		if !(((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
		x5 = x5.wrapping_add(1u32) & x4;
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2.wrapping_shr(32u64 as u32) as u32);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u32).write_unaligned(x1.wrapping_add(1u32));
}

/// `fx_wants`.
pub(super) unsafe fn i77bf2ce460d4341b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 256);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t7, 256);
		let t9 = splat(1u32);
		let t10 = ceq_r(t8, t9);
		let t11 = live & t10;
		if any(&t11) {
			let t12 = !x2;
			let t13 = ix_on(t11, t0);
			let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 256);
			let t15 = cne_r(t14, t9);
			let t16 = t12 | t15;
			let t17 = splat(0i32 as u32);
			let t18: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x1[r]), vreinterpretq_s32_u32(t17[r]))));
			let t19 = t16 | t18;
			res = bsl_r(t11, t19, res);
			live = live & !t11;
		}
		if any(&live) {
			let t20 = ix_on(live, t0);
			let t21 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t20, 256);
			let t22 = splat(2u32);
			let t23 = ceq_r(t21, t22);
			let t24 = x2 & t23;
			let t25 = splat(0i32 as u32);
			let t26: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x1[r]), vreinterpretq_s32_u32(t25[r]))));
			let t27 = t24 & t26;
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

/// `umax`.
#[inline]
pub(super) unsafe fn i77d0fa05e70b412e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `st_side`.
pub(super) unsafe fn i781c451ddbdf025e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t6 = splat(255u32);
	res = t5 & t6;
	return res;
}

/// `uglycl_gate_run_items_n`.
#[inline]
pub(super) unsafe fn i7823074387708eb5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i78430a0542adede3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i56fb467bf7e6ef31(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn i7854d5b16008f027(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t1 = x1 + t0;
	let t2 = splat(2u32);
	let t3 = t1 - t2;
	let t4: R<2> = lo(t3);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i78558de92f6b1376(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i59c6463343359a71(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic94014b60cd41b88(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = regs2(t8);
		} else {
			t4 = icb4d0604e86c9b86(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12 = clt_r(t4, t11);
		t3 = bsl_r(t2, t12, t3);
	}
	res = t3;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i7866416466651bea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = ie71f38bf8aa650ac(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = splat(x2);
		let t9 = cge_r(t8, x4_44);
		let t10 = t0 & t9;
		{
			let t11 = splat(x2);
			let t12 = clt_r(t11, x4_48);
			let mut t13 = Z2;
			let t14 = t10 & t12;
			let t15 = t10 & !t12;
			{
				t13 = bsl_r(t14, x3, t13);
			}
			{
				t13 = bsl_r(t15, t1, t13);
			}
			res = bsl_r(t10, t13, res);
			live = live & !t10;
		}
		let t16 = t0 & live;
		if any(&t16) {
			x3 = x4_52;
		}
		let t17 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `runs_row_digest`.
pub(super) unsafe fn i787853e1fc92bbae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i61236e0dd72aa90f(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x1);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], x3);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			let t11 = splat(x3);
			t3 = i1c5ec8f209decd30(l, lid0, t0, x0, x1, t11);
		}
		let t12 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t3)))));
		x2 = bsl_w(t0, t12, x2);
		let t13 = t0 & live;
		let t14 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
	return res;
}

/// `wave_semi_scan_inner`.
pub(super) unsafe fn i78b67203ad1deb52(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: *const u8 = core::ptr::null();
	let mut x46: *const u8 = core::ptr::null();
	let mut x47: *const u8 = core::ptr::null();
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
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
		x35 = ib088d4c63183690b(l, lid0, live, x34);
		x36 = 0u32;
		x37 = 0u32;
		x38 = 0u32;
		x39 = i6c8d9ff3a92adc0d(l, lid0, live, x33);
		x40 = (arg2 as *const u32).read_unaligned();
		x41 = 0u32;
		't12: loop {
			if !(x41 < x35) { break; }
			't13: {
				let t14 = i42df9b8a8d868343(l, lid0, live, x34, x41, 3u32);
				x42 = (x34.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x42).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't13;
				}
				let t15 = i9568d7140582a59f(l, lid0, live, x33, x34, x41, x40);
				if t15 {
					x37 = x37.wrapping_add(x42 & 268435455u32);
				} else {
					x36 = x36.wrapping_add(x42 & 268435455u32);
					let t16 = x38;
					x38 = x38.wrapping_add(1u32);
				}
			}
			let t17 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		let t18: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t18 = 0u32;
		} else {
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t18 = ib088d4c63183690b(l, lid0, live, t19);
		}
		x43 = t18;
		let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x44 = ib088d4c63183690b(l, lid0, live, t20);
		let t21: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x43.wrapping_add(x36))) as u64;
		let t22 = i6da19d5d55f35905(l, lid0, live, arg5, 4u32, t21);
		if !(t22) {
			return;
		}
		let t23: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x44.wrapping_add(x37))) as u64;
		let t24 = i6da19d5d55f35905(l, lid0, live, arg5, 7u32, t23);
		if !(t24) {
			return;
		}
		x45 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x48 = x43;
		x49 = x44;
		x50 = 0u32;
		't25: loop {
			if !(x50 < x35) { break; }
			't26: {
				let t27 = i42df9b8a8d868343(l, lid0, live, x34, x50, 3u32);
				x51 = (x34.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x51).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't26;
				}
				let t28 = i9568d7140582a59f(l, lid0, live, x33, x34, x50, x40);
				if t28 {
					let t29 = i42df9b8a8d868343(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x49);
					x49 = x49.wrapping_add(x51 & 268435455u32);
				} else {
					let t30 = i42df9b8a8d868343(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x48);
					x48 = x48.wrapping_add(x51 & 268435455u32);
				}
			}
			let t31 = x50;
			x50 = x50.wrapping_add(1u32);
		}
		(x45.wrapping_add(320usize) as *mut u32).write_unaligned(x48);
		(x45.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x46.wrapping_add(320usize) as *mut u32).write_unaligned(x49);
		(x46.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x47.wrapping_add(336usize) as *mut u64).write_unaligned((x47.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x38 as u64));
	}
}

/// `delta_net_of`.
pub(super) unsafe fn i78d14f7cdcb26625(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = ib124984319f09d93(l, lid0, t0, x1b, x1i, x2, t6);
		let t8 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t7)))));
		x3 = bsl_w(t0, t8, x3);
		let t9 = t0 & live;
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x3 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
	let t11 = iota(x0i);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0b as *const u8, t12, 80);
	x5 = i225409e879c226f2(l, lid0, live, t13);
	let t14 = addrs_w(x5, live);
	let t15 = ix_on(live, t11);
	let t16 = ld_u64(x0b as *const u8, t15, 80);
	let t17 = t16 + splat64(632u64);
	x6 = lda_u32(t17, live);
	let t18: R<2> = lo(x3);
	x7 = t18 & x6;
	let mut t19 = live;
	loop {
		let t20 = splat(if true { u32::MAX } else { 0 });
		t19 = t19 & t20;
		if !any(&t19) { break; }
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t22: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t23 = cat_w(t21, t22);
		let t24 = x5 + t23;
		x8 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t19)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t24)))));
		let t25 = Z2;
		let t26 = ceq_r(x8, t25);
		let t27 = t19 & t26;
		{
			let t28 = splat(0i32 as u32);
			res = bsl_r(t27, t28, res);
			live = live & !t27;
		}
		let t29 = t19 & live;
		if any(&t29) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t30 = t29;
			loop {
				let t31 = iota(x1i);
				let t32 = ix_on(t30, t31);
				let t33 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t32, 80);
				let t34 = splat(x10);
				let t35 = clt_r(t34, t33);
				let t36 = t35 & x9;
				t30 = t30 & t36;
				if !any(&t30) { break; }
				let t37 = ix_on(t30, t11);
				let t38 = ld_u64(x0b as *const u8, t37, 80);
				let t39 = splat(1u32);
				let t40 = x8 - t39;
				let t41: R<4>;
				let t42 = bits(&t30);
				if t42.count_ones() <= 2 {
					let t43 = words4(t38);
					let t44 = words2(t40);
					let mut t45 = [0u32; 16];
					let mut t46 = t42;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], x10);
						let t48: u64 = t47 as u64;
						t45[j] = t48 as u32;
						t45[8 + j] = (t48 >> 32) as u32;
					}
					t41 = regs4(t45);
				} else {
					let t49 = splat(x10);
					t41 = i1c5ec8f209decd30(l, lid0, t30, t38, t40, t49);
				}
				let t50 = splat(x10);
				let t51 = ib124984319f09d93(l, lid0, t30, x1b, x1i, x2, t50);
				let t52 = eq64(t41, t51);
				x9 = bsl_r(t30, t52, x9);
				let t53 = t30 & live;
				let t54 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t55 = t29 & x9;
			if any(&t55) {
				let t56 = ix_on(t55, t11);
				let t57 = ld_u64(x0b as *const u8, t56, 80);
				let t58: R<2>;
				let t59 = bits(&t55);
				if t59.count_ones() <= 2 {
					let t60 = words4(t57);
					let t61 = words2(x7);
					let mut t62 = [0u32; 8];
					let mut t63 = t59;
					while t63 != 0 {
						let j = t63.trailing_zeros() as usize;
						t63 &= t63 - 1;
						let t64 = ic972f38fd6cce83b(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j]);
						t62[j] = vgetq_lane_u32::<0>(t64[0]);
					}
					t58 = regs2(t62);
				} else {
					t58 = if431cad0e85a9ac9(l, lid0, t55, t57, x7);
				}
				res = bsl_r(t55, t58, res);
				live = live & !t55;
			}
		}
		let t65 = t19 & live;
		let t66 = splat(1u32);
		let t67 = x7 + t66;
		x7 = t67 & x6;
		t19 = t19 & live;
	}
	res
}

/// `phase_enckeys`.
pub(super) unsafe fn i79316fbb4e333956(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z2; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z4; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 352);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 352);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<2> = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	x3 = R(core::array::from_fn(|r| vandq_u32(t8[r], vdupq_n_u32(1u32))));
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 352);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<2> = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	x4 = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32(-1))));
	let t13 = ieff4f4cd5216225f(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = x2 * t14;
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18 = x6 + t14;
	x7 = i3fbb7c903d16894b(l, lid0, live, t17, t18);
	let t19 = cge_r(x6, x7);
	let t20 = live & t19;
	{
		live = live & !t20;
	}
	if any(&live) {
		let t21 = Z2;
		x8 = i8b57ac6c2873228c(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25 = t23 - t24;
		let t26 = i8b57ac6c2873228c(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = ib8bc61976d86f639(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29 = cgt_r(x6, t21);
		let mut t30 = Z4;
		let t31 = live & t29;
		let t32 = live & !t29;
		if any(&t31) {
			let t33 = x6 - t24;
			let t34 = i8b57ac6c2873228c(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = bsl_w(t31, t34, t30);
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = bsl_w(t32, t35, t30);
		}
		x12 = t30;
		let t36 = i2cd832293d347ab1(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i49603c8a2b0ca8f2(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39 = clt_r(x16, x7);
			t38 = t38 & t39;
			if !any(&t38) { break; }
			x17 = i8b57ac6c2873228c(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z4;
			let t42 = t38 & t40;
			let t43 = t38 & !t40;
			{
				t41 = bsl_w(t42, x17, t41);
			}
			{
				t41 = bsl_w(t43, x10, t41);
			}
			x10 = bsl_w(t38, t41, x10);
			let t44 = lt64s(x11, x17);
			let mut t45 = Z4;
			let t46 = t38 & t44;
			let t47 = t38 & !t44;
			{
				t45 = bsl_w(t46, x17, t45);
			}
			{
				t45 = bsl_w(t47, x11, t45);
			}
			x11 = bsl_w(t38, t45, x11);
			let t48 = ceq_r(x16, t21);
			let t49 = ne64(x17, x12);
			let t50 = t48 | t49;
			let mut t51 = Z2;
			let t52 = t38 & t50;
			let t53 = t38 & !t50;
			{
				t51 = bsl_r(t52, t24, t51);
			}
			{
				t51 = bsl_r(t53, t21, t51);
			}
			let t54 = x15 + t51;
			x15 = bsl_r(t38, t54, x15);
			x12 = x17;
			let t55 = i7439d479df6ec902(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 8];
			let t57 = words4(x13_0);
			let t58 = words4(x13_8);
			for j in 0..8 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = i9d36d878d8d1dbaf(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = bsl_w(t38, t61, x13_0);
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = bsl_w(t38, t63, x13_8);
			let mut t64 = [[0u8; 16]; 8];
			let t65 = words4(x14_0);
			let t66 = words4(x14_8);
			for j in 0..8 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[8 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i1d982a365fc955e1(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = bsl_w(t38, t69, x14_0);
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = bsl_w(t38, t71, x14_8);
			let t72 = t38 & live;
			let t73 = x16 + t24;
			let t74 = x16;
			x16 = t73;
		}
		x19 = idd9cb147293cdf05(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t75, 352);
		let t77: R<2> = lo(x19);
		let t78 = t76 + cat_w(t77, Z2);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t79, 352);
		let t81 = splat(8u32);
		let t82 = x19 + t81;
		let t83: R<2> = lo(t82);
		let t84 = t80 + cat_w(t83, Z2);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t85, 352);
		let t87 = splat(16u32);
		let t88 = x19 + t87;
		let t89: R<2> = lo(t88);
		let t90 = t86 + cat_w(t89, Z2);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t91, 352);
		let t93 = splat(24u32);
		let t94 = x19 + t93;
		let t95: R<2> = lo(t94);
		let t96 = t92 + cat_w(t95, Z2);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t97, 352);
		let t99 = splat(32u32);
		let t100 = x19 + t99;
		let t101: R<2> = lo(t100);
		let t102 = t98 + cat_w(t101, Z2);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t103, 352);
		let t105 = splat(40u32);
		let t106 = x19 + t105;
		let t107: R<2> = lo(t106);
		let t108 = t104 + cat_w(t107, Z2);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t109, 352);
		let t111 = splat(56u32);
		let t112 = x19 + t111;
		let t113: R<2> = lo(t112);
		let t114 = t110 + cat_w(t113, Z2);
		sta_u32(t114, live, x15);
	}
}

/// `text_ascii`.
pub(super) unsafe fn i7931f2f52c8e6078(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1.wrapping_add(x3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x2)).0;
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `ch_counted`.
pub(super) unsafe fn i798d0bea175c5416(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	let t0 = i3a357f98df726ba0(l, lid0, live, x0, x3);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	x4 = 0i32 != 0;
	x5 = 0u32;
	't1: loop {
		if !(x5 < x1) { break; }
		't2: {
			let t3 = i3a357f98df726ba0(l, lid0, live, x0, x5);
			let mut t4: bool = !t3;
			if !t4 {
				let t5 = i11e4c49613bc6079(l, lid0, live, x0, x2, x5);
				let t6 = i11e4c49613bc6079(l, lid0, live, x0, x2, x3);
				t4 = t5 != t6;
			}
			if t4 {
				break 't2;
			}
			let t7 = id3090f9738a4a3e7(l, lid0, live, x0, x5);
			if ((((t7) & (2u32))) != (0u32)) {
				res = 0i32 != 0;
				return res;
			}
			let t8 = id3090f9738a4a3e7(l, lid0, live, x0, x5);
			if ((((t8) & (1u32))) != (0u32)) {
				x4 = 1i32 != 0;
			}
		}
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `house_probe_inner`.
pub(super) unsafe fn i79c2b77117586029(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x37_8: u32 = 0;
	let [mut x42, mut x46, mut x49, mut x51, mut x50_0, mut x50_4] = [Z2; 6];
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x38 = i4c14ba4ee2514740(l, lid0, splat(u32::MAX), arg1, t0.as_ptr(), arg2);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x41 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x38);
	let t16 = Z2;
	x42 = t16;
	x43 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x40);
	x44 = x30;
	loop {
		let t17 = iota(x44);
		let t18 = splat(x41);
		let t19 = clt_r(t17, t18);
		if !all(&t19) { break; }
		let t20 = ie89589967b21ea84(l, lid0, splat(u32::MAX), t0.as_ptr(), x39, x40, x43, x37_8, x44);
		let mut t21 = Z2;
		let t22 = !t20;
		{
			let t23 = splat(1u32);
			t21 = bsl_r(t20, t23, t21);
		}
		{
			t21 = bsl_r(t22, t16, t21);
		}
		x42 = x42 + t21;
		x44 = x44.wrapping_add(x31);
	}
	let mut t24 = live;
	loop {
		let t25 = iota(x44);
		let t26 = splat(x41);
		let t27 = clt_r(t25, t26);
		t24 = t24 & t27;
		if !any(&t24) { break; }
		let t28 = ie89589967b21ea84(l, lid0, t24, t0.as_ptr(), x39, x40, x43, x37_8, x44);
		let mut t29 = Z2;
		let t30 = t24 & t28;
		let t31 = t24 & !t28;
		{
			let t32 = splat(1u32);
			t29 = bsl_r(t30, t32, t29);
		}
		{
			t29 = bsl_r(t31, t16, t29);
		}
		let t33 = x42 + t29;
		x42 = bsl_r(t24, t33, x42);
		let t34 = t24 & live;
		x44 = x44.wrapping_add(x31);
	}
	let t35 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x42, x30, x31, shared);
	x42 = splat(t35);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t36 = iota(x30);
		let t37 = ceq_r(t36, t16);
		let t38 = live & t37;
		{
			let t39 = splat64(x40 as usize as u64);
			let t40 = i40237ba8c1f6ecbd(l, lid0, t38, t39, x42);
			let t41 = bits(&t38);
			if t41 != 0 {
			    let j = 31 - t41.leading_zeros() as usize;
			    (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t40)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x45 = (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x46 = t16;
	x47 = 0u32;
	loop {
		if !(x47 < x41) { break; }
		x48 = x30.wrapping_add(x47);
		let t42 = iota(x48);
		let t43 = splat(x41);
		let t44 = clt_r(t42, t43);
		let mut t45: R<2> = t44;
		if any(&t44) {
			let t46 = ie89589967b21ea84(l, lid0, t44, t0.as_ptr(), x39, x40, x43, x37_8, x48);
			t45 = bsl_r(t44, t46, t45);
		}
		let mut t47 = Z2;
		let t48 = !t45;
		{
			let t49 = splat(1u32);
			t47 = bsl_r(t45, t49, t47);
		}
		{
			t47 = bsl_r(t48, t16, t47);
		}
		x49 = t47;
		let t50 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), x49, x30, x31, shared);
		let t51 = iota(0u32);
		x50_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 8);
		x50_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t51, 8);
		let t52 = cne_r(x49, t16);
		let t53 = splat(if x45 != 4294967295u32 { u32::MAX } else { 0 });
		let t54 = t52 & t53;
		if any(&t54) {
			let t55 = splat(x45);
			let t56 = t55 + x46;
			x51 = t56 + x50_0;
			x52 = 0u32;
			loop {
				if !(x52 < 4u32) { break; }
				let t57: R<4>;
				let t58 = bits(&t54);
				if t58.count_ones() <= 2 {
					let mut t59 = [0u32; 16];
					let mut t60 = t58;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x39, x48.wrapping_add(j as u32), x52);
						let t62: u64 = t61 as u64;
						t59[j] = t62 as u32;
						t59[8 + j] = (t62 >> 32) as u32;
					}
					t57 = regs4(t59);
				} else {
					t57 = ia800141171dd07c5(l, lid0, t54, x39, x48, x52);
				}
				let t63 = bits(&t54);
				if t63.count_ones() <= 2 {
					let t64 = words2(x51);
					let t65 = words4(t57);
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x40, t64[j], x52, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64);
					}
				} else {
					let t67 = splat64(x40 as usize as u64);
					let t68 = splat(x52);
					i7c9459bd73b0d288(l, lid0, t54, t67, x51, t68, t57);
				}
				let t69 = x52;
				x52 = x52.wrapping_add(1u32);
			}
			x53 = 0u32;
			loop {
				if !(x53 < 3u32) { break; }
				let t70: R<4>;
				let t71 = bits(&t54);
				if t71.count_ones() <= 2 {
					let mut t72 = [0u32; 16];
					let mut t73 = t71;
					while t73 != 0 {
						let j = t73.trailing_zeros() as usize;
						t73 &= t73 - 1;
						let t74 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x38, x48.wrapping_add(j as u32), x53);
						let t75: u64 = t74 as u64;
						t72[j] = t75 as u32;
						t72[8 + j] = (t75 >> 32) as u32;
					}
					t70 = regs4(t72);
				} else {
					let t76 = splat64(x38 as usize as u64);
					let t77 = splat(x53);
					t70 = i1c5ec8f209decd30(l, lid0, t54, t76, t42, t77);
				}
				let t78 = bits(&t54);
				if t78.count_ones() <= 2 {
					let t79 = words2(x51);
					let t80 = words4(t70);
					let mut t81 = t78;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x40, t79[j], 4u32.wrapping_add(x53), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64);
					}
				} else {
					let t82 = splat64(x40 as usize as u64);
					let t83 = splat(4u32.wrapping_add(x53));
					i7c9459bd73b0d288(l, lid0, t54, t82, x51, t83, t70);
				}
				let t84 = x53;
				x53 = x53.wrapping_add(1u32);
			}
			let t85 = splat64(x40 as usize as u64);
			let t86 = splat(1i32 as u32);
			if2d9ee10ba66f5ab(l, lid0, t54, t85, x51, t86);
		}
		if (((x48) as u64 + 7) <= u32::MAX as u64 && ((x48) as u64) >= ((x41) as u64)) {
		} else if ((x48) as u64 + 7) < ((x41) as u64) {
			let t87 = cne_r(x49, t16);
			let t88 = splat(if x45 != 4294967295u32 { u32::MAX } else { 0 });
			let t89 = t87 & t88;
			let mut t90 = Z2;
			let t91 = !t89;
			{
				let t92 = splat(1u32);
				t90 = bsl_r(t89, t92, t90);
			}
			{
				t90 = bsl_r(t91, t16, t90);
			}
			let t93: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x48.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
			let t94 = words2(t93);
			stjf_u32(t90, |j| (x39 as *mut u8).add(t94[j] as usize * 1));
		} else {
			let t95 = splat(x41);
			let t96 = clt_r(t42, t95);
			let t97 = live & t96;
			{
				let t98 = cne_r(x49, t16);
				let t99 = splat(if x45 != 4294967295u32 { u32::MAX } else { 0 });
				let t100 = t98 & t99;
				let mut t101 = Z2;
				let t102 = t97 & t100;
				let t103 = t97 & !t100;
				{
					let t104 = splat(1u32);
					t101 = bsl_r(t102, t104, t101);
				}
				{
					t101 = bsl_r(t103, t16, t101);
				}
				let t105: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x48.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
				let t106 = words2(t105);
				stj_u32(t97, t101, |j| (x39 as *mut u8).add(t106[j] as usize * 1));
			}
		}
		x46 = x46 + x50_4;
		x47 = x47.wrapping_add(x31);
	}
}

/// `order_passes_items_n`.
pub(super) unsafe fn i79d41da413dfbde0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i82acf252ea7e1c6e(l, lid0, live, x0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = i87c56e5e4d20cdae(l, lid0, live, x7, x6_128, x6_108);
	}
	res = t1;
	return res;
}

/// `wave_head_count_items_inner`.
pub(super) unsafe fn i79f205a9814b33a5(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i0f9d610d3f7caa08(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i0f9d610d3f7caa08(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `ic_words`.
pub(super) unsafe fn i7a07396f215cbf07(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1 = x0 * cat_w(t0, Z2);
	let t2 = t1 + splat64(63u64);
	let t3 = splat(64u32);
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	res = t7 + splat64(1u64);
	return res;
}

/// `ukl_max`.
#[inline]
pub(super) unsafe fn i7a2757b57baefce5(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `src_get`.
pub(super) unsafe fn i7a33b5654aaa4574(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 280);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 280);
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
		let t16 = ia7668092b7bff449(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 280);
			let t22 = i68c77dd4f62c132e(l, lid0, t18, x0b, x0i, t21, x3, x2);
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

/// `text_char`.
pub(super) unsafe fn i7a843731b7f7d17b(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `kill_less`.
pub(super) unsafe fn i7abf894af2b501d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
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

/// `enc_put`.
pub(super) unsafe fn i7ad05e0c882b1f5c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<2>, x5: u32, x6: R<2>, x7: u32, arg5: *const u8) -> R<2> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x2 + t0;
	let t2 = splat(a0);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(4u32);
	let t5 = x2 + t4;
	let t6 = splat(a1);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(8u32);
	let t9 = x2 + t8;
	let t10 = splat(a2);
	let t11 = words2(t9);
	stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(12u32);
	let t13 = x2 + t12;
	let t14 = splat(a3);
	let t15 = words2(t13);
	stj_u32(live, t14, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = splat(16u32);
	let t17 = x2 + t16;
	let t18 = splat(a4);
	let t19 = words2(t17);
	stj_u32(live, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
	let t20 = x2 + t16;
	let t21 = t20 + t4;
	let t22 = words2(t21);
	stj_u32(live, t0, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = splat(24u32);
	let t24 = x2 + t23;
	let t25 = splat64(a5 as u64);
	let t26 = words2(t24);
	stj_u64(live, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
	let t27 = splat(32u32);
	let t28 = x2 + t27;
	let t29 = splat64(a6 as u64);
	let t30 = words2(t28);
	stj_u64(live, t29, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(40u32);
	let t32 = x2 + t31;
	let t33 = splat64(a7 as u64);
	let t34 = words2(t32);
	stj_u64(live, t33, |j| (x0 as *mut u8).add(t34[j] as usize * 1));
	let t35 = splat(48u32);
	let t36 = x2 + t35;
	i56bee6919b727b41(l, lid0, live, x0, t36, t0, t0, 8u32);
	let t37 = splat(56u32);
	let t38 = x2 + t37;
	i56bee6919b727b41(l, lid0, live, x0, t38, t0, t0, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i000ecac8fc8f5f39(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x11, t39);
	let t41 = live & t40;
	{
		let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t41, t42, res);
		live = live & !t41;
	}
	if any(&live) {
		let t43 = x2 + t35;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(t43);
			let t46 = words2(x11);
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t45[j], t46[j], x9, 8u32);
			}
		} else {
			let t48 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t43, x11, t48, 8u32);
		}
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words2(x2);
			let t51 = words2(x4);
			let t52 = words2(x6);
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t50[j], x9, 0u32, t51[j], x5, t52[j], x7);
			}
		} else {
			let t54 = splat(x9);
			i68732970d93581a7(l, lid0, live, x1, x2, t54, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t55, res);
			live = live & !live;
		}
		if any(&live) {
			let t56 = x2 + t37;
			let t57 = splat(8u32.wrapping_mul(x9));
			let t58 = x11 + t57;
			let t59 = bits(&live);
			if t59.count_ones() <= 2 {
				let t60 = words2(t56);
				let t61 = words2(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t60[j], t61[j], x10, 8u32);
				}
			} else {
				let t63 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t56, t58, t63, 8u32);
			}
			let t64 = bits(&live);
			if t64.count_ones() <= 2 {
				let t65 = words2(x2);
				let t66 = words2(x4);
				let t67 = words2(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t65[j], x10, 1u32, t66[j], x5, t67[j], x7);
				}
			} else {
				let t69 = splat(x10);
				i68732970d93581a7(l, lid0, live, x1, x2, t69, 1u32, x4, x5, x6, x7);
			}
			let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t70, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_same`.
pub(super) unsafe fn i7b03b5ff272c8194(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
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
		let t37 = i00ee299cbc4d8f2f(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i00ee299cbc4d8f2f(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = bsl_r(t26, t39, x14);
		let t40 = t26 & live;
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `probe_may`.
pub(super) unsafe fn i7b0880ef4082aeb4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z2; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i722fb90b65ee32d6(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(432u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = 0u32;
	let t4 = x3 + splat64(24u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let mut t6 = live;
	loop {
		let t7 = splat(x4);
		let t8 = clt_r(t7, x5);
		t6 = t6 & t8;
		if !any(&t6) { break; }
		let mut t9 = Z2;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t10 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		let t12 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t13: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
		let t14 = x3 + splat64(x6 as u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x6 as u64) as u64 as usize));
		let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
		let t17 = splat(16u32);
		let t18 = t16 & t17;
		let t19 = Z2;
		let t20 = cne_r(t18, t19);
		let t21 = iota(x0i);
		let t22 = ix_on(t6, t21);
		let t23 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t22, 352);
		let t24 = ceq_r(x7, t23);
		let t25 = t20 & t24;
		let t26 = ne64(x8, splat64(0u64));
		x9 = t25 & t26;
		x10 = 0u32;
		let mut t27 = t6;
		loop {
			let t28 = splat(x10);
			let t29 = clt_r(t28, x7);
			let t30 = t29 & x9;
			t27 = t27 & t30;
			if !any(&t27) { break; }
			let t31 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t32: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t33 = ldj_u8(|j| (t32[j] as *const u8) as *const u8);
			let t34: R<2>;
			let t35 = bits(&t27);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x10);
					t36[j] = t38;
				}
				t34 = regs2(t36);
			} else {
				let t39: R<2> = R(core::array::from_fn(|r| vmulq_u32(t21[r], vdupq_n_u32(352))));
				let t40: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t21[r], vdupq_n_u32(352))));
				let t41 = cat_w(lo(t39), lo(t40));
				let t42 = splat64(x0b as usize as u64) + t41;
				let t43 = cat_w(lo(t42), hi(t42));
				let t44 = splat(x10);
				t34 = i1f7911cc5fc8b50a(l, lid0, t27, t43, t44);
			}
			let t45 = ceq_r(t33, t34);
			x9 = bsl_r(t27, t45, x9);
			let t46 = t27 & live;
			let t47 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t48 = !x9;
		let t49 = t6 & t48;
		if any(&t49) {
			t9 = t9 | t49;
		}
		let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
		if any(&t50) {
			let t51: R<4>;
			let t52 = bits(&t50);
			if t52.count_ones() <= 2 {
				let mut t53 = [0u32; 16];
				let mut t54 = t52;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
					let t56: u64 = t55 as u64;
					t53[j] = t56 as u32;
					t53[8 + j] = (t56 >> 32) as u32;
				}
				t51 = regs4(t53);
			} else {
				let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t21[r], vdupq_n_u32(352))));
				let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t21[r], vdupq_n_u32(352))));
				let t59 = cat_w(lo(t57), lo(t58));
				let t60 = splat64(x0b as usize as u64) + t59;
				let t61 = cat_w(lo(t60), hi(t60));
				t51 = if5b4bcc41cd9f87d(l, lid0, t50, t61, 0u32);
			}
			x11 = t51;
			let t62 = ix_on(t50, t21);
			let t63 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t62, 352);
			let t64 = splat(1u32);
			let t65 = cgt_r(t63, t64);
			let t66 = t50 & t65;
			if any(&t66) {
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t67 = t66;
				loop {
					let t68 = ix_on(t67, t21);
					let t69 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t68, 352);
					let t70 = splat(x13);
					let t71 = clt_r(t70, t69);
					t67 = t67 & t71;
					if !any(&t67) { break; }
					let t72: R<4>;
					let t73 = bits(&t67);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 16];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x13);
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t72 = regs4(t74);
					} else {
						let t78: R<2> = R(core::array::from_fn(|r| vmulq_u32(t21[r], vdupq_n_u32(352))));
						let t79: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t21[r], vdupq_n_u32(352))));
						let t80 = cat_w(lo(t78), lo(t79));
						let t81 = splat64(x0b as usize as u64) + t80;
						let t82 = cat_w(lo(t81), hi(t81));
						t72 = if5b4bcc41cd9f87d(l, lid0, t67, t82, x13);
					}
					let t83 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t67)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x12)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t72)))));
					x12 = bsl_w(t67, t83, x12);
					let t84 = t67 & live;
					let t85 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t86 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t66)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x12)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
				x11 = bsl_w(t66, t86, x11);
			}
			let t87: R<2> = lo(x8);
			let t88 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<8>(words2(t50)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x11)))));
			let t89 = regs2(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_bloom_may(::rerail_ukl_lanes::of_mask::<8>(words2(t50)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t87)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t88)))));
			let t90 = ceq_r(t89, t19);
			let t91 = t50 & t90;
			{
				let t92 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t91, t92, res);
				live = live & !t91;
			}
		}
		let t93 = t6 & live;
		let t94 = x4;
		x4 = x4.wrapping_add(1u32);
		t6 = t6 & live;
	}
	if any(&live) {
		let t95 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t95, res);
		live = live & !live;
	}
	res
}

/// `clif_f17_start`.
#[inline]
pub(super) unsafe fn i7b62ae3aba1f4cfa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i5b3a543f3ae7355b(l, lid0, live, x0, x1, x2, x3);
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))));
	return res;
}

/// `clif_f16_size`.
pub(super) unsafe fn i7bb3c8e2cad34dbd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = i23286fbabe815282(l, lid0, live, x0, x1, x2, x3);
	let t0 = splat(1u32);
	let t1 = lo(x4) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x4, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i7a2757b57baefce5(l, lid0, t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i9e9132d00a9df235(l, lid0, t5, t7, 1u32);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_encsum_inner`.
pub(super) unsafe fn i7bdec581499500b0(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ia683930e0f316f52(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		iaafc637742b5e9b7(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x32);
	}
}

