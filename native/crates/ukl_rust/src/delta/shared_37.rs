//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_get`.
pub(super) unsafe fn iafd14c18336caf38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	ied0335fec0661bcb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1 = x1 - t0;
		let t2 = splat64(a2 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = iafb2cfadabd7f763(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<4>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6 = x1 - t5;
		let t7 = splat64(a4 as usize as u64);
		t4 = i80d994ca27dbd6c7(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9 = x1 - t8;
		let t10 = splat64(a4 as usize as u64);
		t4 = i65892bd76409583f(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `sk_atomic_less`.
pub(super) unsafe fn iaff159e42d515186(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x1 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x0i[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x0i[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z2;
		let t6 = cne_r(x2, t5);
		t4 = t4 & t6;
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8 = x2 - t7;
		x3 = ife9d57c6dc79fc4e(l, lid0, t4, x1, x2, t8);
		let t9 = ceq_r(x3, x2);
		let t10 = t4 & t9;
		{
			live = live & !t10;
		}
		let t11 = t4 & live;
		if any(&t11) {
			x2 = x3;
		}
		let t12 = t4 & live;
		t4 = t4 & live;
	}
}

/// `wv_xfits_but`.
pub(super) unsafe fn ib02059e02284ea1a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 144);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(t3);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = regs2(t8);
		} else {
			t4 = icbe997ebadc373c4(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x6);
		let t12 = clt_r(t11, t4);
		t0 = t0 & t12;
		if !any(&t0) { break; }
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x6);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x6);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x7 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 144);
		let t22: R<2> = lo(x7);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 144);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 144);
			let t32 = splat(x6);
			let t33 = iea76f0c8991c66be(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 144);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 144);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 144);
			let t40 = splat(4u32);
			let t41 = x7 + t40;
			let t42: R<2> = lo(t41);
			let t43 = t39 + cat_w(t42, Z2);
			let t44 = lda_u32(t43, t27);
			let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t46 = splat(255u32);
			let t47 = t45 & t46;
			let t48 = iea76f0c8991c66be(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50 = t27 & t49;
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t50, t51, res);
				live = live & !t50;
			}
		}
		let t52 = t0 & !t26;
		if any(&t52) {
			let t53 = splat(x6);
			let t54 = cne_r(t53, x5);
			let t55 = t52 & t54;
			let mut t56: R<2> = t54;
			if any(&t55) {
				let t57: R<2>;
				let t58 = bits(&t55);
				if t58.count_ones() <= 2 {
					let t59 = words2(x1);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i7c395f9954614df1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t59[j], x6);
						t60[j] = vgetq_lane_u32::<0>(t62[0]);
					}
					t57 = regs2(t60);
				} else {
					let t63 = splat(x6);
					t57 = i2a6e4b0d30a15954(l, lid0, t55, x0b, x0i, x1, t63);
				}
				t56 = bsl_r(t55, t57, t56);
			}
			let t64 = t52 & t56;
			let mut t65: R<2> = t56;
			if any(&t64) {
				let t66 = ix_on(t64, t1);
				let t67 = ld_u64(x0b as *const u8, t66, 144);
				let t68 = ix_on(t64, t1);
				let t69 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t68, 144);
				let t70 = splat(x6);
				let t71 = iea76f0c8991c66be(l, lid0, t64, t67, t69, x2, x3, x4, t70);
				let t72 = splat(x6);
				let t73 = i21151b3742d5a4c8(l, lid0, t64, x0b, x0i, x1, t72);
				let t74 = ne64(t71, t73);
				t65 = bsl_r(t64, t74, t65);
			}
			let t75 = t52 & t65;
			{
				let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t75, t76, res);
				live = live & !t75;
			}
		}
		let t77 = t0 & live;
		let t78 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t79 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t79, res);
		live = live & !live;
	}
	res
}

/// `po_entry`.
pub(super) unsafe fn ib036520a2234e830(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>, x4: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7, mut x9] = [Z2; 3];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i03a0909294a60189(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	let t1 = iota(x1i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x1b as *const u8, t2, 128);
	let t4 = i56fe35dc4b42b2c4(l, lid0, live, x0, x1b, x1i, x2);
	let t5 = iec951196566f6949(l, lid0, live, t3, x5, t4);
	let t6 = cne_r(t5, t0);
	let t7 = live & t6;
	{
		res = bsl_r(t7, t0, res);
		live = live & !t7;
	}
	if any(&live) {
		x6 = t0;
		x7 = lo(x5);
		x8 = 0u32;
		let t8 = ix_on(live, t1);
		let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 128);
		let t10 = t9 + splat64(320u64);
		x9 = lda_u32(t10, live);
		let mut t11 = live;
		loop {
			let t12 = bits(&t11);
			if t12.count_ones() <= 2 {
				let mut t13 = t12;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = words2(x6);
					let mut x6_j: u32 = t14[j];
					let t15 = words2(x7);
					let mut x7_j: u32 = t15[j];
					let mut x8_j: u32 = x8;
					let t16 = words2(x9);
					let mut x9_j: u32 = t16[j];
					loop {
						let mut t17: bool = x8_j < x9_j;
						if t17 {
							t17 = x6_j == 4294967295u32;
						}
						if !t17 { break; }
						let mut t18: bool = x7_j != 0u32;
						if t18 {
							t18 = (((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)) as usize as u64) as u64).wrapping_add(8u64) as *const *const u8).read_unaligned().wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8_j).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned() == x7_j;
						}
						if t18 {
							x6_j = x8_j;
						}
						let t19 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t20 = words2(x6);
					t20[j] = x6_j as u32;
					x6 = regs2(t20);
				}
				break;
			}
			let t21 = splat(x8);
			let t22 = clt_r(t21, x9);
			let t23 = ceq_r(x6, t0);
			let t24 = t22 & t23;
			t11 = t11 & t24;
			if !any(&t11) { break; }
			let t25 = Z2;
			let t26 = cne_r(x7, t25);
			let t27 = ix_on(t11, t1);
			let t28 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t27, 128);
			let t29 = t28 + splat64(384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8).wrapping_add(0u32))) as u64);
			let t30 = lda_u32(t29, t11);
			let t31 = ceq_r(t30, x7);
			let t32 = t26 & t31;
			let t33 = t11 & t32;
			{
				let t34 = splat(x8);
				x6 = bsl_r(t33, t34, x6);
			}
			let t35 = t11 & live;
			let t36 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t37 = ceq_r(x6, t0);
		let t38 = live & t37;
		{
			res = bsl_r(t38, t0, res);
			live = live & !t38;
		}
		if any(&live) {
			let t39 = ix_on(live, t1);
			let t40 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t39, 128);
			let t41 = splat(8u32);
			let t42 = t41 * x6;
			let t43 = splat(3u32);
			let t44 = t42 + t43;
			let t45 = splat(4u32);
			let t46 = t45 * t44;
			let t47 = splat(384u32);
			let t48 = t47 + t46;
			let t49: R<2> = lo(t48);
			let t50 = t40 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, live);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t51, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
			let t52 = ix_on(live, t1);
			let t53 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t52, 128);
			let t54 = t41 * x6;
			let t55 = splat(2u32);
			let t56 = t54 + t55;
			let t57 = t45 * t56;
			let t58 = t47 + t57;
			let t59: R<2> = lo(t58);
			let t60 = t53 + cat_w(t59, Z2);
			let t61 = lda_u32(t60, live);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t61, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			res = bsl_r(live, x6, res);
			live = live & !live;
		}
	}
	res
}

/// `wave_seed_open_items_inner`.
pub(super) unsafe fn ib05f64599413e2b9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i7a6ea09ec350b933(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7a6ea09ec350b933(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `ix_of`.
pub(super) unsafe fn ib06c396f4e9470e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 312] {
	let mut x2 = [0u8; 312];
	let mut live = k;
	let mut res: [u8; 312] = [0u8; 312];
	if !any(&live) { return res; }
	let t0 = i506ec0c0a150216d(l, lid0, live, x0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8) as *mut u8, 216); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u32).write_unaligned(t1);
	let t2 = i120d37b0b793a85f(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u8, 80); }
	let t3 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u32).write_unaligned((x1.wrapping_add((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(1u32);
	loop {
		if !(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned() < ((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *const u32).read_unaligned()) { break; }
		((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned().wrapping_mul(2u32));
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 312]).read_unaligned();
	return res;
}

/// `sk_cell`.
pub(super) unsafe fn ib0878767ac240d2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2 = clt_r(x1, t0);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, t0, t3);
	}
	let t6 = t1 + t3;
	let t7 = splat(1u32);
	res = t6 - t7;
	return res;
}

/// `fr_len`.
#[inline]
pub(super) unsafe fn ib088d4c63183690b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ib08d0af99551e023(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<4>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let t13 = words2(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9ffe2023ea0d1fe7(l, lid0, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = regs4(t14);
		} else {
			t9 = if4624b6b32bf87eb(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `wave_head_write_items_n`.
#[inline]
pub(super) unsafe fn ib0b661c789cd88e0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `sort_items`.
pub(super) unsafe fn ib0eeb4d2eb0ebbbe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ifa83f7d732412d41(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

/// `fx_hi`.
pub(super) unsafe fn ib0f6739f443623fd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ibff6960bac777ab6(l, lid0, live, x0b, x0i, x1);
	let t1 = i70938383b8ec30c3(l, lid0, live, x0b, x0i);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = iota(x0i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 144);
		let t8 = splat(4u32);
		let t9 = t8 * x1;
		let t10 = splat(448u32);
		let t11 = t10 + t9;
		let t12: R<2> = lo(t11);
		let t13 = t7 + cat_w(t12, Z2);
		let t14 = lda_u32(t13, t3);
		t2 = bsl_r(t3, t14, t2);
	}
	{
		let t15 = Z2;
		t2 = bsl_r(t4, t15, t2);
	}
	res = t0 - t2;
	return res;
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn ib13af61765e5a2b3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = if760e5411abc21d8(l, lid0, live, arg0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `order_rank_items_n`.
pub(super) unsafe fn ib15f82c0e62f7ec6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_108;
	}
	res = t1;
	return res;
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn ib161abb0e61ee47a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ib18d3d1961d02e55(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z2;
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
		let t3 = ib9ad02f920ed03d6(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5 = cge_r(x2, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(x4_48);
			let t8 = clt_r(x2, t7);
			let mut t9 = Z2;
			let t10 = t6 & t8;
			let t11 = t6 & !t8;
			{
				t9 = bsl_r(t10, x3, t9);
			}
			{
				t9 = bsl_r(t11, t1, t9);
			}
			res = bsl_r(t6, t9, res);
			live = live & !t6;
		}
		let t12 = t0 & live;
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `rows_init`.
pub(super) unsafe fn ib1aa4692930c7f40(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i44cba45c1a449cc7(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `wave_head_window_items_n`.
#[inline]
pub(super) unsafe fn ib1d2e5fb00cf7ec7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ib1e2701c2bff8491(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i28cd41d04e698da9(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `st_counted`.
pub(super) unsafe fn ib20786128e90e4c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(16777216u32);
	let t6 = t4 & t5;
	let t7 = Z2;
	res = cne_r(t6, t7);
	return res;
}

/// `own_print`.
pub(super) unsafe fn ib216f3d1cd42f9b3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = ieea177f13d5cd47c(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = bsl_w(t0, t7, x4);
		let t8 = t0 & live;
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = lo(t10);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ib22974c45b223b2c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = id32b86ce211559fa(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `drop_parts_header_items_inner`.
pub(super) unsafe fn ib22f56fa725050eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i8e80a719c2a1b05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8e80a719c2a1b05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `layer_part`.
pub(super) unsafe fn ib2681b627c3889d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i155e2e3d3c310fd2(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i75e0822080ef6781(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x2, x3);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-1))));
		let t5: R<4>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = words2(x5);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[8 + j] = vgetq_lane_u32::<0>(t10[2]);
			}
			t5 = regs4(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z2;
			t5 = iafb2cfadabd7f763(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14 = t2 & t13;
		{
			let t15 = splat(1u32);
			let t16 = x5 + t15;
			x2 = bsl_r(t14, t16, x2);
		}
		let t17 = t2 & !t13;
		{
			x3 = bsl_r(t17, x5, x3);
		}
	}
	let t18 = clt_r(x2, x4);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21: R<4>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words2(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[8 + j] = vgetq_lane_u32::<0>(t26[2]);
			}
			t21 = regs4(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z2;
			t21 = iafb2cfadabd7f763(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = bsl_r(t19, t29, t20);
	}
	let mut t30 = Z2;
	let t31 = live & t20;
	let t32 = live & !t20;
	{
		t30 = bsl_r(t31, x2, t30);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = bsl_r(t32, t33, t30);
	}
	res = t30;
	return res;
}

/// `ch_item_flags`.
#[inline]
pub(super) unsafe fn ib26cc1947431fdf4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wn_claim`.
#[inline(never)]
pub(super) unsafe fn ib27756f799afaf3c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1ac3501ae3eaa512(l, lid0, live, x0, x1);
	x5 = t0.wrapping_sub(1u32);
	x6 = if367ad1970037c8d(l, lid0, live, x0, x1);
	x7 = i91891642d5ebc35e(l, lid0, live, x0, x1);
	let t1 = ic8851979f0de5265(l, lid0, live, x2, x3b, x3i, x4);
	let t2 = splat(x5);
	x8 = t1 & t2;
	x9 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = splat(if x9 <= x5 { u32::MAX } else { 0 });
		t3 = t3 & t4;
		if !any(&t3) { break; }
		let t5 = splat(x7);
		let t6 = x8 * t5;
		let t7 = splat(x6);
		x10 = t7 + t6;
		let t8: R<2> = lo(x10);
		let t9 = splat64(x0 as usize as u64) + cat_w(t8, Z2);
		x11 = cat_w(lo(t9), hi(t9));
		let t10 = addrs_w(x11, t3);
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(x11);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, x11);
		}
		let t17 = Z2;
		let t18 = ceq_r(t11, t17);
		let t19 = t3 & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21 = splat(3u32);
			let t22 = ife9d57c6dc79fc4e(l, lid0, t19, x11, t17, t21);
			let t23 = ceq_r(t22, t17);
			t20 = bsl_r(t19, t23, t20);
		}
		let t24 = t3 & t20;
		if any(&t24) {
			let t25 = splat(4u32);
			let t26 = x10 + t25;
			let t27 = words2(t26);
			stj_u32(t24, x2, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
			x12 = 0u32;
			let mut t28 = t24;
			loop {
				let t29 = splat(x12);
				let t30 = clt_r(t29, x4);
				t28 = t28 & t30;
				if !any(&t28) { break; }
				let t31 = iota(x3i);
				let t32 = ix_on(t28, t31);
				let t33 = ld_u64(x3b.wrapping_add((x12 as u64).wrapping_mul(8u64) as usize) as *const u8, t32, 136);
				let t34 = splat(8u32);
				let t35 = x10 + t34;
				let t36 = splat(8u32.wrapping_mul(x12));
				let t37 = t35 + t36;
				let t38 = words2(t37);
				stj_u64(t28, t33, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
				let t39 = t28 & live;
				let t40 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t41 = bits(&t24);
			if t41.count_ones() <= 2 {
				let mut t42 = t41;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t24);
			}
			let t43 = bits(&t24);
			if t43.count_ones() <= 2 {
				let t44 = words4(x11);
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					id2b74a05461dc3bb(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, 1u32);
				}
			} else {
				let t46 = splat(1u32);
				i6af184a55b33fc5a(l, lid0, t24, x11, t46);
			}
			let t47: u32;
			if ((x1) == (0u32)) {
				t47 = 8u32;
			} else {
				t47 = 20u32;
			}
			let t48 = i10f8f4ce6b9f29da(l, lid0, t24, x0.wrapping_add(384usize).wrapping_add((t47 as u64) as usize), 1u32);
			let t49: u32;
			if ((x1) == (0u32)) {
				t49 = 12u32;
			} else {
				t49 = 24u32;
			}
			let t50 = i10f8f4ce6b9f29da(l, lid0, t24, x0.wrapping_add(384usize).wrapping_add((t49 as u64) as usize), 1u32);
			res = bsl_r(t24, x10, res);
			live = live & !t24;
		}
		let t51 = t3 & live;
		if any(&t51) {
			let t52 = splat(1u32);
			let t53 = x8 + t52;
			let t54 = splat(x5);
			x8 = t53 & t54;
		}
		let t55 = t3 & live;
		let t56 = x9;
		x9 = x9.wrapping_add(1u32);
		t3 = t3 & live;
	}
	if any(&live) {
		let t57 = splat(4294967295u32);
		res = bsl_r(live, t57, res);
		live = live & !live;
	}
	res
}

/// `k0_doc`.
pub(super) unsafe fn ib28306d6ee9446db(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 176] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 176] = [0u8; 176];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = i36f569fabe94e15a(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 176]).read_unaligned();
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ib28a0df4955f9cdd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `wn_reach`.
#[inline]
pub(super) unsafe fn ib2989c8fdf5272b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if8e107dcb6aa9c81(l, lid0, live, x0);
	let t1 = i0f83a68b3595c22b(l, lid0, live, x1);
	res = 384u32.wrapping_add(t0).wrapping_add(t1);
	return res;
}

/// `po_close`.
pub(super) unsafe fn ib2b083a11fee0d85(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: &mut R<4>, x3: &mut R<4>, x4: &mut R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x6 = 0u32;
		let mut t3 = t0;
		loop {
			let t4 = iota(x1i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t5, 128);
			let t7 = splat(x6);
			let t8 = clt_r(t7, t6);
			t3 = t3 & t8;
			if !any(&t3) { break; }
			let mut t9 = Z2;
			let t10 = shr64((*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0], (x6 as u64) as u32);
			let t11 = splat(1u32);
			let t12 = lo(t10) & t11;
			let t13 = ne64(cat_w(t12, Z2), splat64(0u64));
			let t14 = t3 & t13;
			if any(&t14) {
				t9 = t9 | t14;
			}
			let t15: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r])));
			if any(&t15) {
				let t16 = splat(x6);
				let t17 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0];
				let t18 = i40e9a731118790d4(l, lid0, t15, x0, x1b, x1i, t16, t17, &mut x7);
				let t19 = Z2;
				let t20 = ceq_r(x7, t19);
				let t21 = t15 & !t20;
				let mut t22: R<2> = t20;
				if any(&t21) {
					let t23 = splat(x6);
					let t24 = i476d0f00a2483ac2(l, lid0, t21, x0, x1b, x1i, t23, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
					let t25 = !t24;
					t22 = bsl_r(t21, t25, t22);
				}
				let t26 = t15 & t22;
				if any(&t26) {
					t9 = t9 | t26;
				}
				let t27: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t15[r], live[r]), t9[r])));
				if any(&t27) {
					let t28 = splat(x6);
					let t29 = ic881dd3c277a4458(l, lid0, t27, x0, x1b, x1i, t28, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
					let t30 = iota(0u32);
					let t31 = ix_on(t27, t30);
					let t32 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 48);
					let t33 = ceq_r(t32, t19);
					let t34 = t27 & t33;
					{
						let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t34, t35, res);
						live = live & !t34;
					}
					let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t27[r], live[r]), t9[r])));
					if any(&t36) {
						let t37: R<4>;
						let t38 = bits(&t36);
						if t38.count_ones() <= 2 {
							let t39 = words4((*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
							let t40 = words4((*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
							let mut t41 = [0u32; 16];
							let mut t42 = t38;
							while t42 != 0 {
								let j = t42.trailing_zeros() as usize;
								t42 &= t42 - 1;
								let t43: *const u8 = ((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t44 = i43ec83f4a3e2ab28(l, lid0, splat(u32::MAX), t43, (t39[8 + j] as u64) << 32 | t39[j] as u64, (t40[8 + j] as u64) << 32 | t40[j] as u64);
								let t45: u64 = t44;
								t41[j] = t45 as u32;
								t41[8 + j] = (t45 >> 32) as u32;
							}
							t37 = regs4(t41);
						} else {
							t37 = i04604ba59332ca76(l, lid0, t36, t29.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
						}
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t36, t37, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
						let t46 = ix_on(t36, t30);
						let t47 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t46, 48);
						let t48: R<4>;
						let t49 = bits(&t36);
						if t49.count_ones() <= 2 {
							let t50 = words4((*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
							let t51 = words4(t47);
							let mut t52 = [0u32; 16];
							let mut t53 = t49;
							while t53 != 0 {
								let j = t53.trailing_zeros() as usize;
								t53 &= t53 - 1;
								let t54 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t50[8 + j] as u64) << 32 | t50[j] as u64, (t51[8 + j] as u64) << 32 | t51[j] as u64);
								let t55: u64 = t54;
								t52[j] = t55 as u32;
								t52[8 + j] = (t55 >> 32) as u32;
							}
							t48 = regs4(t52);
						} else {
							t48 = i6ed99ee7df14066b(l, lid0, t36, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0], t47);
						}
						(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t36, t48, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
						let t56 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] | splat64(1u64.wrapping_shl((x6 as u64) as u32));
						(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(t36, t56, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
						let t57 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x5 = bsl_r(t36, t57, x5);
					}
				}
			}
			let t58 = t3 & live;
			let t59 = x6;
			x6 = x6.wrapping_add(1u32);
			t3 = t3 & live;
		}
		let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t60) {
			let t61 = !x5;
			let t62 = t60 & t61;
			{
				let t63 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t62, t63, res);
				live = live & !t62;
			}
		}
		let t64 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `ch_pv_step`.
#[inline(never)]
pub(super) unsafe fn ib2ca9a300acb7bc1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x6] = [Z2; 2];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = x3;
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = splat(2u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t7, 56);
		let t9: R<2>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = words4(x1);
			let t12 = words2(t8);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 20u32);
				t13[j] = t15;
			}
			t9 = regs2(t13);
		} else {
			t9 = i1d6107b802806e0e(l, lid0, t5, x1, t8, 20u32);
		}
		let t16 = Z2;
		let t17 = cne_r(t9, t16);
		t6 = bsl_r(t5, t17, t6);
	}
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x2b.wrapping_add(52u64 as usize) as *const u8, t18, 56);
	let t20 = splat(1u32);
	let t21 = cne_r(t19, t20);
	let t22 = t6 & t21;
	let t23 = live & t22;
	if any(&t23) {
		let t24 = Z2;
		let t25 = ceq_r(x3, t24);
		let t26 = t23 & t25;
		{
			let t27 = splat(4294967294u32);
			res = bsl_r(t26, t27, res);
			live = live & !t26;
		}
		let t28 = t23 & live;
		if any(&t28) {
			let t29 = x3 - t20;
			x4 = bsl_r(t28, t29, x4);
		}
	}
	if any(&live) {
		let t30 = ix_on(live, t0);
		let t31 = ld_u32(x2b.wrapping_add(52u64 as usize) as *const u8, t30, 56);
		let t32 = ceq_r(t31, t3);
		let t33 = live & t32;
		{
			let t34 = splat(4294967295u32);
			res = bsl_r(t33, t34, res);
			live = live & !t33;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t35, 56);
			let t37: R<2>;
			let t38 = bits(&live);
			if t38.count_ones() <= 2 {
				let t39 = words4(x1);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 44u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i1d6107b802806e0e(l, lid0, live, x1, t36, 44u32);
			}
			let t44 = splat(1008u32);
			let t45 = t37 & t44;
			let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(t45[r], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))));
			x5 = cat_w(lo(t46), Z2);
			let t47 = ix_on(live, t0);
			let t48 = ld_u64(x2b as *const u8, t47, 56);
			let t49 = ix_on(live, t0);
			let t50 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t49, 56);
			let t51 = splat64(0i64 as u64);
			x6 = i7dbdae0436ccd8e1(l, lid0, live, x0, t48, t50, 1i32 != 0, t51, t51);
			let mut t52 = live;
			loop {
				let t53 = splat(4294967295u32);
				let t54 = cne_r(x6, t53);
				t52 = t52 & t54;
				if !any(&t52) { break; }
				let mut t55 = Z2;
				let t56 = ix_on(t52, t0);
				let t57 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t56, 56);
				let t58 = ix_on(t52, t0);
				let t59 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t58, 56);
				let t60 = icf626096bdf400eb(l, lid0, t52, x0, x1, t57, t59, x6);
				let t61 = !t60;
				let t62 = t52 & !t61;
				let mut t63: R<2> = t61;
				if any(&t62) {
					let t64 = ix_on(t62, t0);
					let t65 = ld_u32(x2b.wrapping_add(52u64 as usize) as *const u8, t64, 56);
					let t66 = ceq_r(t65, t20);
					let t67 = t62 & t66;
					let mut t68: R<2> = t66;
					if any(&t67) {
						let t69 = i01879d3765351561(l, lid0, t67, x0, x6);
						let t70 = eq64(t69, x5);
						t68 = bsl_r(t67, t70, t68);
					}
					t63 = bsl_r(t62, t68, t63);
				}
				let t71 = t52 & t63;
				if any(&t71) {
					t55 = t55 | t71;
				}
				let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t52[r], live[r]), t55[r])));
				if any(&t72) {
					let t73 = Z2;
					let t74 = ceq_r(x4, t73);
					let t75 = t72 & t74;
					{
						res = bsl_r(t75, x6, res);
						live = live & !t75;
					}
					let t76: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t72[r], live[r]), t55[r])));
					if any(&t76) {
						let t77 = x4;
						x4 = x4 + t76;
					}
				}
				let t78 = t52 & live;
				if any(&t78) {
					let t79 = ix_on(t78, t0);
					let t80 = ld_u64(x2b as *const u8, t79, 56);
					let t81 = ix_on(t78, t0);
					let t82 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t81, 56);
					let t83 = i13051206617fb895(l, lid0, t78, x0, x6);
					let t84 = i01879d3765351561(l, lid0, t78, x0, x6);
					let t85 = i7dbdae0436ccd8e1(l, lid0, t78, x0, t80, t82, 0i32 != 0, t83, t84);
					x6 = bsl_r(t78, t85, x6);
				}
				t52 = t52 & live;
			}
			if any(&live) {
				let t86 = splat(4294967295u32);
				res = bsl_r(live, t86, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `probe_price`.
pub(super) unsafe fn ib2d5cb9a8be0cedc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x5, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x5);
		let t5: R<2> = lo(x2);
		let t6 = splat(15u32);
		x7 = t5 & t6;
		let t7 = iota(0u32);
		let t8 = ix_on(t0, t7);
		let t9 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t8, 80);
		let t10 = tst_r(t9, t9);
		let mut t11 = Z2;
		let t12 = t0 & t10;
		let t13 = t0 & !t10;
		if any(&t12) {
			let t14 = Z2;
			let t15 = cgt_r(x3, t14);
			let t16 = ix_on(t12, t7);
			let t17 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t16, 80);
			let t18 = splat(8u32);
			let t19 = t18 * x7;
			let t20 = splat(648u32);
			let t21 = t20 + t19;
			let t22: R<2> = lo(t21);
			let t23 = t17 + cat_w(t22, Z2);
			let t24 = lda_u64(t23, t12);
			let t25 = ne64(t24, splat64(0u64));
			let t26 = t15 & t25;
			let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t26[r])));
			t11 = bsl_r(t12, t27, t11);
		}
		if any(&t13) {
			let t28: R<2>;
			let t29 = bits(&t13);
			if t29.count_ones() <= 2 {
				let t30 = words4(x2);
				let t31 = words2(x3);
				let mut t32 = [0u32; 8];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t35 = i9d3d6e130e646e21(l, lid0, splat(u32::MAX), t34, (t30[8 + j] as u64) << 32 | t30[j] as u64, t31[j]);
					t32[j] = if t35 { u32::MAX } else { 0 };
				}
				t28 = regs2(t32);
			} else {
				t28 = i716590d17d40a01a(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r])));
			t11 = bsl_r(t13, t36, t11);
		}
		x8 = tst_r(t11, t11);
		let mut t37 = Z4;
		let t38 = t0 & x8;
		let t39 = t0 & !x8;
		{
			let t40 = splat64(1u64);
			t37 = bsl_w(t38, t40, t37);
		}
		if any(&t39) {
			let t41 = ix_on(t39, t7);
			let t42 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t41, 80);
			let t43 = ix_on(t39, t7);
			let t44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t43, 80);
			let t45 = t42 - t44;
			let t46 = cat_w(lo(t45), Z2);
			t37 = bsl_w(t39, t46, t37);
		}
		let t47 = x4 + t37;
		x4 = bsl_w(t0, t47, x4);
		let t48 = ix_on(t0, t7);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t48, 80);
		let t49 = t0 & live;
	}
	res = x4;
	return res;
}

/// `probe_open_within`.
pub(super) unsafe fn ib2dcaace3064fe0c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z2; 19];
	let [mut x15, mut x18] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 208);
		let t8 = Z2;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10 = clt_r(x3, x2);
			let t11 = iota(x1i);
			let t12 = ix_on(t9, t11);
			let t13 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t12, 80);
			let t14 = clt_r(x3, t13);
			let t15 = t10 & t14;
			let t16 = t9 & t15;
			let mut t17: R<2> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t11);
				let t19 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
				let t20: R<2> = lo(x3);
				let t21 = t19 + cat_w(t20, Z2);
				let t22 = lda_u8(t21, t16);
				let t23: R<2>;
				let t24 = bits(&t16);
				if t24.count_ones() <= 2 {
					let t25 = words2(x3);
					let mut t26 = [0u32; 8];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t25[j]);
						t26[j] = t28;
					}
					t23 = regs2(t26);
				} else {
					let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
					let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
					let t31 = cat_w(lo(t29), lo(t30));
					let t32 = splat64(x0b as usize as u64) + t31;
					let t33 = cat_w(lo(t32), hi(t32));
					t23 = icf0024cbfeca44f8(l, lid0, t16, t33, x3);
				}
				let t34 = ceq_r(t22, t23);
				t17 = bsl_r(t16, t34, t17);
			}
			t9 = t9 & t17;
			if !any(&t9) { break; }
			let t35 = x3;
			x3 = x3 - t9;
		}
		let t36 = ceq_r(x3, x2);
		let t37 = iota(x1i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t38, 80);
		let t40 = clt_r(x2, t39);
		let t41 = t36 & t40;
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 80);
		let t44: R<2> = lo(x2);
		let t45 = t43 + cat_w(t44, Z2);
		let t46 = lda_u8(t45, live);
		let t47 = ix_on(live, t0);
		let t48 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t47, 208);
		let t49 = ceq_r(t46, t48);
		let t50 = t41 & t49;
		let t51 = live & t50;
		if any(&t51) {
			let t52 = ix_on(t51, t37);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 80);
			let t53 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t53, 80);
			let mut t54 = t51;
			loop {
				let t55 = clt_r(x4, x5);
				t54 = t54 & t55;
				if !any(&t54) { break; }
				let t56 = x4 + x5;
				x6 = R(core::array::from_fn(|r| vshlq_u32(t56[r], vdupq_n_s32(-1))));
				let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t59 = cat_w(lo(t57), lo(t58));
				let t60 = splat64(x0b as usize as u64) + t59;
				let t61 = cat_w(lo(t60), hi(t60));
				let t62 = ic7cfba02c40bfdae(l, lid0, t54, t61, x1b, x1i, x6, x2);
				let t63 = splat(0i32 as u32);
				let t64: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t62[r]), vreinterpretq_s32_u32(t63[r]))));
				let t65 = t54 & t64;
				{
					let t66 = splat(1u32);
					let t67 = x6 + t66;
					x4 = bsl_r(t65, t67, x4);
				}
				let t68 = t54 & !t64;
				{
					x5 = bsl_r(t68, x6, x5);
				}
			}
			x7 = x4;
			let t69 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t69, 80);
			let mut t70 = t51;
			loop {
				let t71 = clt_r(x4, x5);
				t70 = t70 & t71;
				if !any(&t70) { break; }
				let t72 = x4 + x5;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t72[r], vdupq_n_s32(-1))));
				let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t75 = cat_w(lo(t73), lo(t74));
				let t76 = splat64(x0b as usize as u64) + t75;
				let t77 = cat_w(lo(t76), hi(t76));
				let t78 = ic7cfba02c40bfdae(l, lid0, t70, t77, x1b, x1i, x8, x2);
				let t79 = splat(0i32 as u32);
				let t80: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t78[r]), vreinterpretq_s32_u32(t79[r]))));
				let t81 = t70 & t80;
				{
					let t82 = splat(1u32);
					let t83 = x8 + t82;
					x4 = bsl_r(t81, t83, x4);
				}
				let t84 = t70 & !t80;
				{
					x5 = bsl_r(t84, x8, x5);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t85 = t51;
			loop {
				let t86 = clt_r(x4, x5);
				t85 = t85 & t86;
				if !any(&t85) { break; }
				let t87 = x4 + x5;
				x10 = R(core::array::from_fn(|r| vshlq_u32(t87[r], vdupq_n_s32(-1))));
				let t88 = ix_on(t85, t0);
				let t89 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t88, 208);
				let t90 = id32b86ce211559fa(l, lid0, t85, x1b, x1i, x10, t89);
				let t91 = ix_on(t85, t0);
				let t92 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t91, 208);
				let t93 = lt64s(t90, t92);
				let t94 = t85 & t93;
				{
					let t95 = splat(1u32);
					let t96 = x10 + t95;
					x4 = bsl_r(t94, t96, x4);
				}
				let t97 = t85 & !t93;
				{
					x5 = bsl_r(t97, x10, x5);
				}
			}
			x11 = x4;
			x5 = x9;
			let mut t98 = t51;
			loop {
				let t99 = clt_r(x4, x5);
				t98 = t98 & t99;
				if !any(&t98) { break; }
				let t100 = x4 + x5;
				x12 = R(core::array::from_fn(|r| vshlq_u32(t100[r], vdupq_n_s32(-1))));
				let t101 = ix_on(t98, t0);
				let t102 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t101, 208);
				let t103 = id32b86ce211559fa(l, lid0, t98, x1b, x1i, x12, t102);
				let t104 = ix_on(t98, t0);
				let t105 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t104, 208);
				let t106 = ge64s(t105, t103);
				let t107 = t98 & t106;
				{
					let t108 = splat(1u32);
					let t109 = x12 + t108;
					x4 = bsl_r(t107, t109, x4);
				}
				let t110 = t98 & !t106;
				{
					x5 = bsl_r(t110, x12, x5);
				}
			}
			let t111 = words2(t0);
			stj_u32(t51, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t111[j] as usize * 208));
			let t112 = words2(t0);
			stj_u32(t51, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t112[j] as usize * 208));
			let t113 = words2(t0);
			stj_u32(t51, x11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t113[j] as usize * 208));
			let t114 = words2(t0);
			stj_u32(t51, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t114[j] as usize * 208));
			let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t51, t115, res);
			live = live & !t51;
		}
		if any(&live) {
			x13 = 0u32;
			let t116: R<2>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let mut t118 = [0u32; 8];
				let mut t119 = t117;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t118[j] = t120;
				}
				t116 = regs2(t118);
			} else {
				t116 = if0d8b5b59f0be40f(l, lid0, live, x1b, x1i);
			}
			x14 = t116;
			let mut t121 = live;
			loop {
				let t122 = splat(x13);
				let t123 = clt_r(t122, x14);
				t121 = t121 & t123;
				if !any(&t121) { break; }
				let mut t124 = Z2;
				let t125: R<4>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let mut t127 = [0u32; 16];
					let mut t128 = t126;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x13);
						let t130: u64 = t129 as usize as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t125 = regs4(t127);
				} else {
					t125 = ia40b53429d39a233(l, lid0, t121, x1b, x1i, x13);
				}
				x15 = t125;
				let t131 = addrs_w(x15, t121);
				let t132 = x15 + splat64(4u64);
				let t133: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(4u64 as u64 as usize));
				let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
				let t135 = splat(2u32);
				let t136 = ceq_r(t134, t135);
				let t137 = x15 + splat64(0u64);
				let t138: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(0u64 as u64 as usize));
				let t139 = ldj_u32(|j| (t138[j] as *const u8) as *const u8);
				let t140 = cgt_r(t139, x2);
				let t141 = t136 & t140;
				let t142 = t121 & t141;
				let mut t143: R<2> = t141;
				if any(&t142) {
					let t144: R<2>;
					let t145 = bits(&t142);
					if t145.count_ones() <= 2 {
						let t146 = words4(x15);
						let t147 = words2(x2);
						let mut t148 = [0u32; 8];
						let mut t149 = t145;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8, t147[j]);
							t148[j] = t150;
						}
						t144 = regs2(t148);
					} else {
						t144 = ifb0d6a70d95b3f3a(l, lid0, t142, x15, x2);
					}
					let t151 = ix_on(t142, t0);
					let t152 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t151, 208);
					let t153 = ceq_r(t144, t152);
					t143 = bsl_r(t142, t153, t143);
				}
				x16 = t143;
				x17 = 0u32;
				let mut t154 = t121;
				loop {
					let t155 = splat(x17);
					let t156 = clt_r(t155, x2);
					let t157 = t156 & x16;
					t154 = t154 & t157;
					if !any(&t154) { break; }
					let t158: R<2>;
					let t159 = bits(&t154);
					if t159.count_ones() <= 2 {
						let t160 = words4(x15);
						let mut t161 = [0u32; 8];
						let mut t162 = t159;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t160[8 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8, x17);
							t161[j] = t163;
						}
						t158 = regs2(t161);
					} else {
						let t164 = splat(x17);
						t158 = ifb0d6a70d95b3f3a(l, lid0, t154, x15, t164);
					}
					let t165: R<2>;
					let t166 = bits(&t154);
					if t166.count_ones() <= 2 {
						let mut t167 = [0u32; 8];
						let mut t168 = t166;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
							t167[j] = t169;
						}
						t165 = regs2(t167);
					} else {
						let t170: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t171: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64(x0b as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						let t175 = splat(x17);
						t165 = icf0024cbfeca44f8(l, lid0, t154, t174, t175);
					}
					let t176 = ceq_r(t158, t165);
					x16 = bsl_r(t154, t176, x16);
					let t177 = t154 & live;
					let t178 = x17;
					x17 = x17.wrapping_add(1u32);
				}
				let t179 = !x16;
				let t180 = t121 & t179;
				if any(&t180) {
					t124 = t124 | t180;
				}
				let t181: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t121[r], live[r]), t124[r])));
				if any(&t181) {
					let t182 = splat(4u32);
					let t183 = words2(t0);
					stj_u32(t181, t182, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t183[j] as usize * 208));
					let t184 = cne_r(x2, t8);
					let t185 = t181 & t184;
					{
						let t186: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t187: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t188 = cat_w(lo(t186), lo(t187));
						let t189 = splat64(x0b as usize as u64) + t188;
						let t190 = cat_w(lo(t189), hi(t189));
						i99c1e613c9cca619(l, lid0, t185, t190, x15);
					}
					let t191 = t181 & !t184;
					if any(&t191) {
						let t192 = ix_on(t191, t37);
						x18 = ld_u64(x1b as *const u8, t192, 80);
						let t193 = addrs_w(x18, t191);
						let t194 = x15 - x18;
						let t195: u64 = 1i64 as u64;
						let t196 = splat(t195 as u32);
						let t197 = splat((t195 >> 32) as u32);
						let (mut t198xl, mut t198xh, mut t198yl, mut t198yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t198xl.as_mut_ptr().add(0), t194[0]); vst1q_u32(t198xh.as_mut_ptr().add(0), t194[2]); vst1q_u32(t198yl.as_mut_ptr().add(0), t196[0]); vst1q_u32(t198yh.as_mut_ptr().add(0), t197[0]);
						vst1q_u32(t198xl.as_mut_ptr().add(4), t194[1]); vst1q_u32(t198xh.as_mut_ptr().add(4), t194[3]); vst1q_u32(t198yl.as_mut_ptr().add(4), t196[1]); vst1q_u32(t198yh.as_mut_ptr().add(4), t197[1]);
						for j in 0..8 { let q = (((t198xh[j] as u64) << 32 | t198xl[j] as u64) as i64).checked_div(((t198yh[j] as u64) << 32 | t198yl[j] as u64) as i64).unwrap_or(0) as u64; t198xl[j] = q as u32; t198xh[j] = (q >> 32) as u32; }
						let t199: R<2> = R([vld1q_u32(t198xl.as_ptr().add(0)), vld1q_u32(t198xl.as_ptr().add(4))]);
						let t200: R<2> = R([vld1q_u32(t198xh.as_ptr().add(0)), vld1q_u32(t198xh.as_ptr().add(4))]);
						let t201 = cat_w(t199, t200);
						x19 = lo(t201);
						let t202 = splat(40u32);
						let t203 = x19 + t202;
						let t204: R<2>;
						let t205 = bits(&t191);
						if t205.count_ones() <= 2 {
							let t206 = words4(x18);
							let t207 = words2(t203);
							let mut t208 = [0u32; 8];
							let mut t209 = t205;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t206[8 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8, t207[j], 4u32);
								t208[j] = t210;
							}
							t204 = regs2(t208);
						} else {
							t204 = i1c43e472eaa43ec5(l, lid0, t191, x18, t203, 4u32);
						}
						let t211 = words2(t0);
						stj_u32(t191, t204, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t211[j] as usize * 208));
						let t212 = words2(t0);
						stj_u32(t191, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t212[j] as usize * 208));
						let t213 = x19 + t202;
						let t214: R<2>;
						let t215 = bits(&t191);
						if t215.count_ones() <= 2 {
							let t216 = words4(x18);
							let t217 = words2(t213);
							let mut t218 = [0u32; 8];
							let mut t219 = t215;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i73dce52077d13813(l, lid0, splat(u32::MAX), ((t216[8 + j] as u64) << 32 | t216[j] as u64) as usize as *const u8, t217[j]);
								t218[j] = t220;
							}
							t214 = regs2(t218);
						} else {
							t214 = ie9d32d32f2cbad6b(l, lid0, t191, x18, t213);
						}
						let t221 = words2(t0);
						stj_u32(t191, t214, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t221[j] as usize * 208));
					}
					let t222 = ix_on(t181, t0);
					x20 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t222, 208);
					let t223 = ix_on(t181, t0);
					x21 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t223, 208);
					let t224 = ix_on(t181, t0);
					x22 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t224, 208);
					let mut t225 = t181;
					loop {
						let t226 = clt_r(x20, x21);
						t225 = t225 & t226;
						if !any(&t225) { break; }
						let t227 = x20 + x21;
						x23 = R(core::array::from_fn(|r| vshlq_u32(t227[r], vdupq_n_s32(-1))));
						let t228: R<2>;
						let t229 = bits(&t225);
						if t229.count_ones() <= 2 {
							let t230 = words2(x23);
							let mut t231 = [0u32; 8];
							let mut t232 = t229;
							while t232 != 0 {
								let j = t232.trailing_zeros() as usize;
								t232 &= t232 - 1;
								let t233 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t230[j]);
								t231[j] = t233;
							}
							t228 = regs2(t231);
						} else {
							let t234: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t235: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t236 = cat_w(lo(t234), lo(t235));
							let t237 = splat64(x0b as usize as u64) + t236;
							let t238 = cat_w(lo(t237), hi(t237));
							t228 = if3e458982472362b(l, lid0, t225, t238, x23);
						}
						let t239 = ix_on(t225, t0);
						let t240 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t239, 208);
						let t241 = id32b86ce211559fa(l, lid0, t225, x1b, x1i, t228, t240);
						let t242 = ix_on(t225, t0);
						let t243 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t242, 208);
						let t244 = lt64s(t241, t243);
						let t245 = t225 & t244;
						{
							let t246 = splat(1u32);
							let t247 = x23 + t246;
							x20 = bsl_r(t245, t247, x20);
						}
						let t248 = t225 & !t244;
						{
							x21 = bsl_r(t248, x23, x21);
						}
					}
					let t249 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t249[j] as usize * 208));
					x21 = x22;
					let mut t250 = t181;
					loop {
						let t251 = clt_r(x20, x21);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let t252 = x20 + x21;
						x24 = R(core::array::from_fn(|r| vshlq_u32(t252[r], vdupq_n_s32(-1))));
						let t253: R<2>;
						let t254 = bits(&t250);
						if t254.count_ones() <= 2 {
							let t255 = words2(x24);
							let mut t256 = [0u32; 8];
							let mut t257 = t254;
							while t257 != 0 {
								let j = t257.trailing_zeros() as usize;
								t257 &= t257 - 1;
								let t258 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t255[j]);
								t256[j] = t258;
							}
							t253 = regs2(t256);
						} else {
							let t259: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t260: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t261 = cat_w(lo(t259), lo(t260));
							let t262 = splat64(x0b as usize as u64) + t261;
							let t263 = cat_w(lo(t262), hi(t262));
							t253 = if3e458982472362b(l, lid0, t250, t263, x24);
						}
						let t264 = ix_on(t250, t0);
						let t265 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t264, 208);
						let t266 = id32b86ce211559fa(l, lid0, t250, x1b, x1i, t253, t265);
						let t267 = ix_on(t250, t0);
						let t268 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t267, 208);
						let t269 = ge64s(t268, t266);
						let t270 = t250 & t269;
						{
							let t271 = splat(1u32);
							let t272 = x24 + t271;
							x20 = bsl_r(t270, t272, x20);
						}
						let t273 = t250 & !t269;
						{
							x21 = bsl_r(t273, x24, x21);
						}
					}
					let t274 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t274[j] as usize * 208));
					let t275 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t181, t275, res);
					live = live & !t181;
				}
				let t276 = t121 & live;
				let t277 = x13;
				x13 = x13.wrapping_add(1u32);
				t121 = t121 & live;
			}
			if any(&live) {
				let t278 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t278, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `sk_atomic_register`.
pub(super) unsafe fn ib2ebf4934e4a0fa4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1 = x1 & t0;
	let t2: R<2> = lo(t1);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z2);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6 = x1 & t5;
	let t7 = splat(8u32);
	x4 = t7 * t6;
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31)))))));
		let t11 = splat(255u32);
		let t12 = t10 & t11;
		let t13 = cge_r(t12, x2);
		let t14 = t8 & t13;
		{
			live = live & !t14;
		}
		let t15 = t8 & live;
		if any(&t15) {
			let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t17 = !t16;
			let t18 = x5 & t17;
			let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t20 = t18 | t19;
			x6 = ife9d57c6dc79fc4e(l, lid0, t15, x3, x5, t20);
			let t21 = ceq_r(x6, x5);
			let t22 = t15 & t21;
			{
				live = live & !t22;
			}
			let t23 = t15 & live;
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24 = t8 & live;
		t8 = t8 & live;
	}
}

/// `ic_get`.
pub(super) unsafe fn ib2eedb7de6deb8a6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z2; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8 = ceq_r(x2, t7);
	let t9 = t8 & live;
	if any(&t9) {
		let t10 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t11: R<2> = lo(x1);
		let t12: R<2> = lo(x3);
		let t13 = cat_w(t11, Z2) * cat_w(t12, Z2);
		let t14 = i8f3062660cf2841b(l, lid0, live, x3);
		let t15 = if686c342a652ee2a(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17 = ceq_r(x2, t16);
	let t18 = t17 & live;
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		let mut t20 = live;
		loop {
			let t21 = x7 - x6;
			let t22 = cgt_r(t21, t7);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32(-1))));
			let t24: R<2>;
			let t25 = bits(&t20);
			if t25.count_ones() <= 2 {
				let t26 = words4(x0);
				let t27 = words2(x8);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ia8b423c11546ccb5(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = id3dcf45f96c227e1(l, lid0, t20, x0, x8);
			}
			let t31 = cle_r(t24, x1);
			let t32 = t20 & t31;
			{
				x6 = bsl_r(t32, x8, x6);
			}
			let t33 = t20 & !t31;
			{
				x7 = bsl_r(t33, x8, x7);
			}
		}
		let t34 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t35: R<2> = lo(x6);
		let t36: R<2> = lo(x3);
		let t37 = cat_w(t35, Z2) * cat_w(t36, Z2);
		let t38 = i8f3062660cf2841b(l, lid0, live, x3);
		let t39 = if686c342a652ee2a(l, lid0, live, t34, t37, t38);
		res = x5 + t39;
		return res;
	}
	let t40 = splat(3u32);
	let t41 = ceq_r(x2, t40);
	let t42 = t41 & live;
	if any(&t42) {
		let t43 = ceq_r(x3, t4);
		let mut t44 = Z4;
		let t45 = live & t43;
		let t46 = live & !t43;
		{
			let t47 = splat64(0u64);
			t44 = bsl_w(t45, t47, t44);
		}
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words4(x0);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8);
					let t54: u64 = t53 as usize as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t48 = regs4(t51);
			} else {
				t48 = i6a77f5b9a2577c76(l, lid0, t46, x0);
			}
			let t55: R<2> = lo(x1);
			let t56: R<2> = lo(x3);
			let t57 = cat_w(t55, Z2) * cat_w(t56, Z2);
			let t58: R<4>;
			let t59 = bits(&t46);
			if t59.count_ones() <= 2 {
				let t60 = words2(x3);
				let mut t61 = [0u32; 16];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t60[j]);
					let t64: u64 = t63;
					t61[j] = t64 as u32;
					t61[8 + j] = (t64 >> 32) as u32;
				}
				t58 = regs4(t61);
			} else {
				t58 = i8f3062660cf2841b(l, lid0, t46, x3);
			}
			let t65: R<4>;
			let t66 = bits(&t46);
			if t66.count_ones() <= 2 {
				let t67 = words4(t48);
				let t68 = words4(t57);
				let t69 = words4(t58);
				let mut t70 = [0u32; 16];
				let mut t71 = t66;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, (t68[8 + j] as u64) << 32 | t68[j] as u64, (t69[8 + j] as u64) << 32 | t69[j] as u64);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t65 = regs4(t70);
			} else {
				t65 = if686c342a652ee2a(l, lid0, t46, t48, t57, t58);
			}
			t44 = bsl_w(t46, t65, t44);
		}
		x9 = t44;
		let t74 = x0 + splat64(32u64);
		let t75 = lda_u64(t74, live);
		let t76 = i3a0e1f38775a9b72(l, lid0, live, x1, t75);
		let t77 = x5 + t76;
		let t78 = x0 + splat64(40u64);
		let t79 = lda_u64(t78, live);
		let t80 = t77 + t79;
		res = t80 + x9;
		return res;
	}
	let t81 = splat(4u32);
	let t82 = ceq_r(x2, t81);
	let t83 = t82 & live;
	if any(&t83) {
		x10 = i33587c85458ef7c7(l, lid0, live, x0);
		let t84 = addrs_w(x10, live);
		x11 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
		let t85 = x0 + splat64(16u64);
		let t86 = lda_u32(t85, live);
		let t87 = cat_w(lo(t86), Z2);
		let t88 = i7a07396f215cbf07(l, lid0, live, t87, x3);
		x12 = t88 * splat64(64u64);
		let t89: R<2> = lo(x11);
		let t90: R<2> = lo(x3);
		let t91 = cat_w(t89, Z2) * cat_w(t90, Z2);
		let t92 = i8f3062660cf2841b(l, lid0, live, x3);
		x13 = if686c342a652ee2a(l, lid0, live, x10, t91, t92);
		let t93: R<2> = lo(x11);
		let t94: R<2> = lo(x4);
		let t95 = cat_w(t93, Z2) * cat_w(t94, Z2);
		let t96 = x12 + t95;
		let t97 = i8f3062660cf2841b(l, lid0, live, x4);
		x14 = if686c342a652ee2a(l, lid0, live, x10, t96, t97);
		let t98 = splat(127u32);
		x15 = lo(x14) & t98;
		let t99 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t100 = shr64(x14, 7u64 as u32);
		let t101 = x1 & t98;
		let t102: R<2> = lo(t101);
		let t103: R<2> = lo(x15);
		let t104 = cat_w(t102, Z2) * cat_w(t103, Z2);
		let t105 = t100 + t104;
		let t106 = i8f3062660cf2841b(l, lid0, live, x15);
		x16 = if686c342a652ee2a(l, lid0, live, t99, t105, t106);
		let t107 = x5 + x13;
		res = t107 + x16;
		return res;
	}
	let t108 = i6a77f5b9a2577c76(l, lid0, live, x0);
	let t109: R<2> = lo(x1);
	let t110: R<2> = lo(x4);
	let t111 = cat_w(t109, Z2) * cat_w(t110, Z2);
	let t112 = i8f3062660cf2841b(l, lid0, live, x4);
	x17 = if686c342a652ee2a(l, lid0, live, t108, t111, t112);
	let t113 = i33587c85458ef7c7(l, lid0, live, x0);
	let t114: R<2> = lo(x3);
	let t115 = x17 * cat_w(t114, Z2);
	let t116 = i8f3062660cf2841b(l, lid0, live, x3);
	let t117 = if686c342a652ee2a(l, lid0, live, t113, t115, t116);
	res = x5 + t117;
	return res;
}

/// `k0_is_shape`.
pub(super) unsafe fn ib2f6d02c137666d5(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let mut t0 = splat(if (x0.wrapping_add(224usize) as *const i64).read_unaligned() == 0i64 { u32::MAX } else { 0 });
	if !((((x0.wrapping_add(224usize) as *const i64).read_unaligned()) == (0i64))) {
		let t1 = ie30197174507ac87(l, lid0, splat(u32::MAX), x0, x1);
		let t2 = splat(18u32);
		t0 = cne_r(t1, t2);
	}
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t0, t3, res);
		live = live & !t0;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), x0, x1, 2u32);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i0b010f8b7f2bb112(l, lid0, live, x0, x1, 2u32);
		}
		x2 = t4;
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x2, t9);
		let t11 = live & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13: R<4>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = words2(x2);
				let mut t16 = [0u32; 16];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i64bc8b8e42ae5ebb(l, lid0, x0, t15[j]);
					let t19: u64 = t18 as u64;
					t16[j] = t19 as u32;
					t16[8 + j] = (t19 >> 32) as u32;
				}
				t13 = regs4(t16);
			} else {
				let t20 = splat64(x0 as usize as u64);
				t13 = i1191676f798a88c6(l, lid0, t11, t20, x2);
			}
			let t21 = eq64(t13, splat64((x0.wrapping_add(224usize) as *const i64).read_unaligned() as u64));
			t12 = bsl_r(t11, t21, t12);
		}
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `src_get`.
pub(super) unsafe fn ib2fb592e40915a2c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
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
		let t16 = i60b7cd42badab747(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = ia4c7ba2e38eb0621(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = i28cd41d04e698da9(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `rr_lang_name`.
pub(super) unsafe fn ib316ba7b47acd3cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `runs_same`.
pub(super) unsafe fn ib31cdc434f95ab52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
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
		let t12: R<4>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = words4(x0);
			let t15 = words2(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], x3);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t12 = regs4(t16);
		} else {
			let t20 = splat(x3);
			t12 = i1c5ec8f209decd30(l, lid0, t0, x0, x2, t20);
		}
		let t21 = ne64(t3, t12);
		let t22 = t0 & t21;
		{
			let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t22, t23, res);
			live = live & !t22;
		}
		let t24 = t0 & live;
		let t25 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t26, res);
		live = live & !live;
	}
	res
}

/// `probe_built`.
pub(super) unsafe fn ib340fd9fe66808b6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>, x4: &mut R<4>) -> R<4> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
	let t1 = Z2;
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4: R<4>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = words2(x1);
			let t7 = words4(x2);
			let t8 = words2(x3);
			let mut t9 = [0u32; 16];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), x0, t6[j], (t7[8 + j] as u64) << 32 | t7[j] as u64, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[2]);
			}
			t4 = regs4(t9);
		} else {
			t4 = i977548d325894b7d(l, lid0, t3, x0, x1, x2, x3);
		}
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t12 = live;
		loop {
			let t13 = splat(4294967295u32);
			let t14 = cne_r(x6, t13);
			t12 = t12 & t14;
			if !any(&t12) { break; }
			let t15 = splat64(x0 as usize as u64);
			let t16 = ief9a5e5d927dcf60(l, lid0, t12, t15, x6);
			let t17 = x5 + splat64(1u64);
			x5 = bsl_w(t12, t17, x5);
			let t18: R<2>;
			let t19 = bits(&t12);
			if t19.count_ones() <= 2 {
				let t20 = words4(x2);
				let t21 = words2(x3);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t25 = i6bab11052000fd37(l, lid0, splat(u32::MAX), t24, (t20[8 + j] as u64) << 32 | t20[j] as u64, t21[j]);
					t22[j] = if t25 { u32::MAX } else { 0 };
				}
				t18 = regs2(t22);
			} else {
				t18 = i2c5dc87b2f70e820(l, lid0, t12, t16.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t26 = !t18;
			let t27 = t12 & t26;
			if any(&t27) {
				let t28 = iota(0u32);
				let t29 = ix_on(t27, t28);
				let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t29, 80);
				let t31 = ix_on(t27, t28);
				let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 80);
				let t33 = t30 - t32;
				let t34: R<2> = lo(t33);
				let t35 = (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] + cat_w(t34, Z2);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t27, t35, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
			}
			let t36 = iota(0u32);
			let t37 = ix_on(t12, t36);
			x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t37, 80);
			let t38 = t12 & live;
		}
		res = bsl_w(live, x5, res);
		live = live & !live;
	}
	res
}

/// `wv_map_entry`.
pub(super) unsafe fn ib345c901cd3f276d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut [R<4>; 16], x5: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = t2 + splat64(360u64);
	x6 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x6, t4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, t4, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = splat(1u32);
		x7 = x6 - t7;
		let t8 = i9092d42e56992cec(l, lid0, live, x3, &mut (*x4), x5);
		x8 = t8 & x7;
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11 = cle_r(t10, x7);
			t9 = t9 & t11;
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 144);
			let t14 = splat(4u32);
			let t15 = t14 * x8;
			let t16 = splat(328u32);
			let t17 = t16 + t15;
			let t18: R<2> = lo(t17);
			let t19 = t13 + cat_w(t18, Z2);
			x10 = lda_u32(t19, t9);
			let t20 = ceq_r(x10, t4);
			let t21 = t9 & t20;
			{
				res = bsl_r(t21, t4, res);
				live = live & !t21;
			}
			let t22 = t9 & live;
			if any(&t22) {
				let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
				let t24 = splat(7u32);
				let t25 = t23 & t24;
				let t26 = ceq_r(t25, x3);
				let t27 = t22 & t26;
				let mut t28: R<2> = t26;
				if any(&t27) {
					let t29 = ie9c260ce626b0dcf(l, lid0, t27, x0, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
					t28 = bsl_r(t27, t29, t28);
				}
				let t30 = t22 & t28;
				{
					res = bsl_r(t30, x10, res);
					live = live & !t30;
				}
				let t31 = t22 & live;
				if any(&t31) {
					let t32 = x8 + t7;
					x8 = t32 & x7;
				}
			}
			let t33 = t9 & live;
			let t34 = x9;
			x9 = x9.wrapping_add(1u32);
			t9 = t9 & live;
		}
		if any(&live) {
			res = bsl_r(live, t4, res);
			live = live & !live;
		}
	}
	res
}

/// `enc_open`.
pub(super) unsafe fn ib360c80d6a32a7e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, arg5: *const u8) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12, mut x15, mut x16, mut x17] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i20fd5c7dce12d036(l, lid0, live, x0);
	let t0: u32;
	if ((x4) > (1u32)) {
		t0 = x4;
	} else {
		t0 = 1u32;
	}
	x5 = t0;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (2u32)) {
		x6 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
		let t1: u32;
		if ((x6) > (1u32)) {
			t1 = x6;
		} else {
			t1 = 1u32;
		}
		x7 = t1;
		x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 16u32, 4u32);
		x9 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 24u32.wrapping_mul(x5), 4u32);
		let t2 = splat(4294967295u32);
		let t3 = ceq_r(x8, t2);
		let t4 = ceq_r(x9, t2);
		let t5 = t3 | t4;
		let t6 = live & t5;
		{
			res = bsl_r(t6, t2, res);
			live = live & !t6;
		}
		if any(&live) {
			let t7 = bits(&live);
			if t7.count_ones() <= 2 {
				let t8 = words2(x8);
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t8[j], 16u32);
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x8, 16u32);
			}
			let t10 = bits(&live);
			if t10.count_ones() <= 2 {
				let t11 = words2(x9);
				let mut t12 = t10;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t11[j], 24u32.wrapping_mul(x5));
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x9, 24u32.wrapping_mul(x5));
			}
			let t13 = Z2;
			let t14 = x8 + t13;
			let t15 = splat(x4);
			let t16 = words2(t14);
			stj_u32(live, t15, |j| (x1 as *mut u8).add(t16[j] as usize * 1));
			let t17 = splat(4u32);
			let t18 = x8 + t17;
			let t19 = splat(x2);
			let t20 = words2(t18);
			stj_u32(live, t19, |j| (x1 as *mut u8).add(t20[j] as usize * 1));
			x10 = 0u32;
			let mut t21 = live;
			loop {
				let t22 = splat(if x10 < x4 { u32::MAX } else { 0 });
				t21 = t21 & t22;
				if !any(&t21) { break; }
				let t23 = splat(x10.wrapping_mul(24u32));
				x11 = x9 + t23;
				x12 = i8eac44cf4742a1ab(l, lid0, t21, arg5, 1u32, 64u32.wrapping_mul(x7), 8u32);
				let t24 = ceq_r(x12, t2);
				let t25 = t21 & t24;
				{
					res = bsl_r(t25, t2, res);
					live = live & !t25;
				}
				let t26 = t21 & live;
				if any(&t26) {
					let t27 = bits(&t26);
					if t27.count_ones() <= 2 {
						let t28 = words2(x12);
						let mut t29 = t27;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t28[j], 64u32.wrapping_mul(x7));
						}
					} else {
						i04835d204196c61c(l, lid0, t26, x1, x12, 64u32.wrapping_mul(x7));
					}
					let t30 = x11 + t13;
					let t31 = splat(x2);
					let t32 = words2(t30);
					stj_u32(t26, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
					let t33 = splat(8u32);
					let t34 = x11 + t33;
					let t35 = splat(1u32);
					let t36 = words2(t34);
					stj_u32(t26, t35, |j| (x1 as *mut u8).add(t36[j] as usize * 1));
					let t37 = splat(16u32);
					let t38 = x11 + t37;
					let t39 = bits(&t26);
					if t39.count_ones() <= 2 {
						let t40 = words2(t38);
						let t41 = words2(x12);
						let mut t42 = t39;
						while t42 != 0 {
							let j = t42.trailing_zeros() as usize;
							t42 &= t42 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t40[j], t41[j], x6, 8u32);
						}
					} else {
						let t43 = splat(x6);
						i56bee6919b727b41(l, lid0, t26, x1, t38, x12, t43, 8u32);
					}
				}
				let t44 = t21 & live;
				let t45 = x10;
				x10 = x10.wrapping_add(1u32);
				t21 = t21 & live;
			}
			if any(&live) {
				let t46 = splat(8u32);
				let t47 = x8 + t46;
				let t48 = bits(&live);
				if t48.count_ones() <= 2 {
					let t49 = words2(t47);
					let t50 = words2(x9);
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t49[j], t50[j], x4, 4u32);
					}
				} else {
					let t52 = splat(x4);
					i56bee6919b727b41(l, lid0, live, x1, t47, x9, t52, 4u32);
				}
				res = bsl_r(live, x8, res);
				live = live & !live;
			}
		}
	}
	if any(&live) {
		let t53 = i506ec0c0a150216d(l, lid0, live, x0);
		x13 = (t53.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
		let t54: u32;
		if ((x13) > (1u32)) {
			t54 = x13;
		} else {
			t54 = 1u32;
		}
		x14 = t54;
		x15 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 112u32, 8u32);
		x16 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 136u32.wrapping_mul(x5), 8u32);
		x17 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 200u32.wrapping_mul(x14), 8u32);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x15, t55);
		let t57 = ceq_r(x16, t55);
		let t58 = t56 | t57;
		let t59 = ceq_r(x17, t55);
		let t60 = t58 | t59;
		let t61 = live & t60;
		{
			res = bsl_r(t61, t55, res);
			live = live & !t61;
		}
		if any(&live) {
			let t62 = bits(&live);
			if t62.count_ones() <= 2 {
				let t63 = words2(x15);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t63[j], 112u32);
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x15, 112u32);
			}
			let t65 = bits(&live);
			if t65.count_ones() <= 2 {
				let t66 = words2(x16);
				let mut t67 = t65;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t66[j], 136u32.wrapping_mul(x5));
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x16, 136u32.wrapping_mul(x5));
			}
			let t68 = bits(&live);
			if t68.count_ones() <= 2 {
				let t69 = words2(x17);
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t69[j], 200u32.wrapping_mul(x14));
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x17, 200u32.wrapping_mul(x14));
			}
			let t71: u32;
			if ((x4) < (8u32)) {
				t71 = x4;
			} else {
				t71 = 8u32;
			}
			x18 = t71;
			let t72 = Z2;
			let t73 = x15 + t72;
			let t74 = splat(x4);
			let t75 = words2(t73);
			stj_u32(live, t74, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
			let t76 = splat(4u32);
			let t77 = x15 + t76;
			let t78 = splat(x2);
			let t79 = words2(t77);
			stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
			let t80 = splat(8u32);
			let t81 = x15 + t80;
			let t82 = splat(x18);
			let t83 = words2(t81);
			stj_u32(live, t82, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			x19 = 0u32;
			loop {
				if !(x19 < x18) { break; }
				let t84 = splat(((a0.wrapping_add((48u32.wrapping_add(x19) as u64) as usize) as *const u8).read_unaligned() as u16) as u32);
				let t85 = words2(x15);
				stj_u16(live, t84, |j| (x1.wrapping_add(16u64 as usize).wrapping_add((2u32.wrapping_mul(x19) as u64) as usize) as *mut u8).add(t85[j] as usize * 1));
				let t86 = x19;
				x19 = x19.wrapping_add(1u32);
			}
			x20 = 0u32;
			loop {
				if !(x20 < x13) { break; }
				let t87: R<2>;
				let t88 = bits(&live);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 8];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = ife423366230c8253(l, lid0, splat(u32::MAX), a0, x20);
						t89[j] = t91;
					}
					t87 = regs2(t89);
				} else {
					let t92 = ife423366230c8253(l, lid0, live, a0, x20);
					t87 = splat(t92);
				}
				let t93 = splat(x20.wrapping_mul(200u32));
				let t94 = x17 + t93;
				let t95 = t94 + t72;
				let t96 = words2(t95);
				stj_u32(live, t87, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
				let t97 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t98 = splat(12u32);
			let t99 = x15 + t98;
			let t100 = splat(x13);
			let t101 = words2(t99);
			stj_u32(live, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = splat(32u32);
			let t103 = x15 + t102;
			let t104 = bits(&live);
			if t104.count_ones() <= 2 {
				let t105 = words2(t103);
				let t106 = words2(x16);
				let mut t107 = t104;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t105[j], t106[j], x4, 8u32);
				}
			} else {
				let t108 = splat(x4);
				i56bee6919b727b41(l, lid0, live, x1, t103, x16, t108, 8u32);
			}
			let t109 = splat(40u32);
			let t110 = x15 + t109;
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = words2(t110);
				let t113 = words2(x17);
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t112[j], t113[j], x13, 8u32);
				}
			} else {
				let t115 = splat(x13);
				i56bee6919b727b41(l, lid0, live, x1, t110, x17, t115, 8u32);
			}
			res = bsl_r(live, x15, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_single`.
pub(super) unsafe fn ib360deddde8ce5f7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>, x3: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z2; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = i7dbdae0436ccd8e1(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x10, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let mut t4 = Z2;
		x7 = i13051206617fb895(l, lid0, t1, x0, x10);
		x8 = i01879d3765351561(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ib22974c45b223b2c(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<2>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as i64);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat64(x1 as usize as u64);
			t9 = i8b09ae887d7f6382(l, lid0, t1, t15, t8);
		}
		let t16 = t1 & !t9;
		let mut t17: R<2> = t9;
		if any(&t16) {
			let t18 = ib22974c45b223b2c(l, lid0, t16, t5, t6, x10, t7);
			let t19: R<4>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 16];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 28u32);
					let t24: u64 = t23 as u64;
					t21[j] = t24 as u32;
					t21[8 + j] = (t24 >> 32) as u32;
				}
				t19 = regs4(t21);
			} else {
				let t25 = i2d811dd0d40d6ed8(l, lid0, t16, x1, 28u32);
				t19 = splat64(t25 as u64);
			}
			let t26 = eq64(t18, t19);
			t17 = bsl_r(t16, t26, t17);
		}
		let t27 = t1 & t17;
		if any(&t27) {
			t4 = t4 | t27;
		}
		let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t4[r])));
		if any(&t28) {
			let t29 = splat(5u32);
			let t30 = ib22974c45b223b2c(l, lid0, t28, t5, t6, x10, t29);
			let t31 = icfb3d2082cf714c9(l, lid0, t28, x0, x2, x3, x7, x8);
			let t32: R<2>;
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let t34 = words4(t30);
				let t35 = words2(t31);
				let mut t36 = [0u32; 8];
				let mut t37 = t33;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t34[8 + j] as u64) << 32 | t34[j] as u64) as i64, t35[j]);
					t36[j] = t38;
				}
				t32 = regs2(t36);
			} else {
				let t39 = splat64(x1 as usize as u64);
				t32 = iec951196566f6949(l, lid0, t28, t39, t30, t31);
			}
			let t40 = ceq_r(t32, t2);
			let t41 = t28 & t40;
			{
				let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t41, t42, res);
				live = live & !t41;
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t4[r])));
			if any(&t43) {
				x11 = ie1c1eedb49888e82(l, lid0, t43, x0, x2, x3, x7, x8, t0);
				let t44 = ceq_r(x11, t2);
				let t45 = t43 & t44;
				{
					let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t45, t46, res);
					live = live & !t45;
				}
				let t47: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t43[r], live[r]), t4[r])));
				if any(&t47) {
					let t48 = cat_w(lo(x11), Z2);
					let t49 = ic09a6fd44be45b2f(l, lid0, t47, x0, x2, t48, &mut x12);
					let t50 = splat(1u32);
					let t51 = cne_r(t49, t50);
					let t52 = t47 & t51;
					{
						let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t52, t53, res);
						live = live & !t52;
					}
					let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t4[r])));
					if any(&t54) {
						let t55 = ne64(x9, x12);
						let t56 = x6 & t55;
						let t57 = t54 & t56;
						{
							let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t57, t58, res);
							live = live & !t57;
						}
						let t59: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t54[r], live[r]), t4[r])));
						if any(&t59) {
							let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = bsl_r(t59, t60, x4);
							let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = bsl_r(t59, t61, x6);
							x9 = bsl_w(t59, x12, x9);
						}
					}
				}
			}
		}
		let t62 = t1 & live;
		let t63 = i7dbdae0436ccd8e1(l, lid0, t62, x0, x2, x3, x5, x7, x8);
		x10 = bsl_r(t62, t63, x10);
		t1 = t1 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `px_hash_row`.
pub(super) unsafe fn ib3a03386339d061d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i6f40dc79b0e1cf37(l, lid0, live, x0, x1, x5);
			x4 = if3e6ac3194b83575(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `ukl_atomic_add`.
pub(super) unsafe fn ib3a2423e48301918(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<2> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	res = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	return res;
}

/// `change_rows_header_items_inner`.
pub(super) unsafe fn ib3a951c98c9a5ba7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i2466e90fdbd8e40f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2466e90fdbd8e40f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `own_alive`.
pub(super) unsafe fn ib3c55599156bb434(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = splat(a1);
	x2 = x1 - t0;
	let t1 = splat64(a2 as usize as u64);
	let t2 = ic2cfa652d24348c0(l, lid0, live, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = words2(x2);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t7[j]);
				t8[j] = t10 as u32;
			}
			t5 = regs2(t8);
		} else {
			t5 = i3cb15ad2945a3dbc(l, lid0, t3, t1, x2);
		}
		let t11 = splat(0i32 as u32);
		let t12: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t5[r]), vreinterpretq_s32_u32(t11[r]))));
		t4 = bsl_r(t3, t12, t4);
	}
	res = t4;
	return res;
}

