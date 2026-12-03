//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_kills`.
pub(super) unsafe fn i41f1cc4cc1655881(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3a546ff9705310ad(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t15 = regs4(t19);
		} else {
			let t23 = splat(5u32);
			t15 = i70f3ea17705bc53e(l, lid0, live, t14, x3, t23);
		}
		let t24: R<2> = lo(t15);
		x4 = t7 + t24;
		let t25 = ix_on(live, t4);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 80);
		let t27: R<4>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words4(t26);
			let t30 = words2(x3);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], 3u32);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[8 + j] = (t34 >> 32) as u32;
			}
			t27 = regs4(t31);
		} else {
			let t35 = splat(3u32);
			t27 = i70f3ea17705bc53e(l, lid0, live, t26, x3, t35);
		}
		x5 = lo(t27);
		x6 = x4;
		x7 = x4 + x5;
		let mut t36 = live;
		loop {
			let t37 = clt_r(x6, x7);
			t36 = t36 & t37;
			if !any(&t36) { break; }
			let t38 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32(-1))));
			let t39 = ix_on(t36, t4);
			let t40 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t39, 80);
			i1138100ff4ca0f4d(l, lid0, t36, t40, 1u32);
			let t41 = ix_on(t36, t4);
			let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 80);
			let t43: R<4>;
			let t44 = bits(&t36);
			if t44.count_ones() <= 2 {
				let t45 = words4(t42);
				let t46 = words2(x8);
				let mut t47 = [0u32; 16];
				let mut t48 = t44;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, t46[j], 1u32);
					let t50: u64 = t49 as u64;
					t47[j] = t50 as u32;
					t47[8 + j] = (t50 >> 32) as u32;
				}
				t43 = regs4(t47);
			} else {
				let t51 = splat(1u32);
				t43 = i70f3ea17705bc53e(l, lid0, t36, t42, x8, t51);
			}
			let t52: R<2> = lo(t43);
			let t53 = clt_r(t52, x2);
			let t54 = t36 & t53;
			{
				let t55 = splat(1u32);
				let t56 = x8 + t55;
				x6 = bsl_r(t54, t56, x6);
			}
			let t57 = t36 & !t53;
			{
				x7 = bsl_r(t57, x8, x7);
			}
		}
		let t58 = x4 + x5;
		let t59 = clt_r(x6, t58);
		let t60 = live & t59;
		let mut t61: R<2> = t59;
		if any(&t60) {
			let t62 = ix_on(t60, t4);
			let t63 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t62, 80);
			let t64: R<4>;
			let t65 = bits(&t60);
			if t65.count_ones() <= 2 {
				let t66 = words4(t63);
				let t67 = words2(x6);
				let mut t68 = [0u32; 16];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 1u32);
					let t71: u64 = t70 as u64;
					t68[j] = t71 as u32;
					t68[8 + j] = (t71 >> 32) as u32;
				}
				t64 = regs4(t68);
			} else {
				let t72 = splat(1u32);
				t64 = i70f3ea17705bc53e(l, lid0, t60, t63, x6, t72);
			}
			let t73: R<2> = lo(t64);
			let t74 = ceq_r(t73, x2);
			t61 = bsl_r(t60, t74, t61);
		}
		res = bsl_r(live, t61, res);
		live = live & !live;
	}
	res
}

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i41f7a573c6422e95(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `one_chunk`.
pub(super) unsafe fn i423a09ceaa830246(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn i428e1d02eebce98c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = ic0d43d129701344d(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ic0d43d129701344d(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `ft_at`.
#[inline]
pub(super) unsafe fn i42df9b8a8d868343(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if736152a29a6eb13(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `fx_inputs`.
pub(super) unsafe fn i42e73497ad22bcfd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 <= 1u32;
	if !t0 {
		t0 = a1 == 2u32;
	}
	res = t0;
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
pub(super) unsafe fn i431ce93450f10a33(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_given`.
pub(super) unsafe fn i4325e1e25eb75546(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t10, 256);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t12, 256);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t14, 256);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(448u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t40, 256);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t42, 256);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t44, 256);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t63 = i369954a1cab35c6b(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = iad83fdcc2136c0f8(l, lid0, t38, x0b.wrapping_add(208u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t67, 256);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t76, 256);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t78, 256);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t80, 256);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t96, 256);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t114, 256);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t122, 256);
					let t124 = splat(x6);
					let t125 = i6e2f85dc8ec72c5e(l, lid0, t120, x0b, x0i, t123, x3, x4, x5, t124);
					let t126 = ix_on(t120, t0);
					let t127 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t126, 256);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t128, 256);
					let t130 = splat(4u32);
					let t131 = x7 + t130;
					let t132: R<2> = lo(t131);
					let t133 = t129 + cat_w(t132, Z2);
					let t134 = lda_u32(t133, t120);
					let t135: R<2> = R(core::array::from_fn(|r| vshlq_u32(t134[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t136 = splat(255u32);
					let t137 = t135 & t136;
					let t138 = i6e2f85dc8ec72c5e(l, lid0, t120, x0b, x0i, t127, x3, x4, x5, t137);
					let t139 = ne64(t125, t138);
					t121 = bsl_r(t120, t139, t121);
				}
				let t140 = t95 & t121;
				{
					let t141 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t140, t141, res);
					live = live & !t140;
				}
				let t142 = t95 & live;
				if any(&t142) {
					let t143 = splat(4u32);
					let t144 = ceq_r(x8, t143);
					let t145 = splat(5u32);
					let t146 = ceq_r(x8, t145);
					let t147 = t144 | t146;
					let t148 = t142 & t147;
					let mut t149: R<2> = t147;
					if any(&t148) {
						let t150 = ix_on(t148, t0);
						let t151 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t150, 256);
						let t152 = splat(x6);
						let t153 = i6e2f85dc8ec72c5e(l, lid0, t148, x0b, x0i, t151, x3, x4, x5, t152);
						let t154 = ix_on(t148, t0);
						let t155 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t154, 256);
						let t156: R<4>;
						let t157 = bits(&t148);
						if t157.count_ones() <= 2 {
							let t158 = words4(t155);
							let t159 = words2(x7);
							let mut t160 = [0u32; 16];
							let mut t161 = t157;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j]);
								let t163: u64 = t162 as u64;
								t160[j] = t163 as u32;
								t160[8 + j] = (t163 >> 32) as u32;
							}
							t156 = regs4(t160);
						} else {
							t156 = i4cd05dd80ba711de(l, lid0, t148, t155, x7);
						}
						let t164 = ne64(t153, t156);
						t149 = bsl_r(t148, t164, t149);
					}
					let t165 = t142 & t149;
					{
						let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t165, t166, res);
						live = live & !t165;
					}
				}
				let t167 = t95 & live;
				let t168 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t169 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t169, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `cache_open_open_inner`.
pub(super) unsafe fn i432fa9288e5ae83d(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: u64 = 0;
	let mut x35: bool = false;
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
		x34 = (arg2 as *const u64).read_unaligned();
		let mut t12: bool = (x33.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t12 {
			t12 = (x33.wrapping_add(328usize) as *const u64).read_unaligned() == x34;
		}
		x35 = t12;
		(x33.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t13: u32;
		if x35 {
			t13 = 1u32;
		} else {
			t13 = 0u32;
		}
		(x33.wrapping_add(344usize) as *mut u64).write_unaligned(t13 as u64);
		if !(x35) {
			(x33.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x33.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x33.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x33.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x33.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x33.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `merge_seal_inner`.
pub(super) unsafe fn i433e01422b5f9735(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t12 = ie27c81ffc5e4013b(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i8011cc25480912c7(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t15: bool = 0i32 != 0;
		if t15 {
			t15 = ((t12.as_ptr().wrapping_add(176usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t15 {
			i9505901154238eaf(l, lid0, live, t14.as_ptr(), 5u32);
		}
		let t16 = i736016fbe3cc6873(l, lid0, live, t14.as_ptr());
		if !(t16) {
			ibdcbba8301f401a5(l, lid0, live, t12.as_ptr(), x35);
		}
		i3e5ba2d02226bc14(l, lid0, live, t12.as_ptr(), t14.as_ptr(), x35, 0u64 as u64 as usize as *const u8);
		let t17 = i736016fbe3cc6873(l, lid0, live, t14.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x35.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = i736016fbe3cc6873(l, lid0, live, t14.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t14.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `room_of_room_of_inner`.
pub(super) unsafe fn i4346fb04f856022a(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x41: [R<2>; 8] = [Z2; 8];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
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
	x37 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x42 = 0u32;
	x43 = 0u32;
	loop {
		if !(x43 < 8u32) { break; }
		let t16 = (x43 as u64).wrapping_mul(4u64) as usize / 4;
		let t17 = Z2;
		x41[t16] = t17;
		let t18 = x43;
		x43 = x43.wrapping_add(1u32);
	}
	x44 = i2f8ba3661375c634(l, lid0, x38);
	x45 = x30;
	loop {
		let t19 = iota(x45);
		let t20 = splat(x44);
		let t21 = clt_r(t19, t20);
		if !all(&t21) { break; }
		let t22 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x38, x45);
		let t23: R<2> = lo(t22);
		let t24 = splat(u32::MAX);
		ia9e6a71d72176419(l, lid0, t24, x37, t23, &mut x41);
		x45 = x45.wrapping_add(x31);
	}
	let mut t25 = live;
	loop {
		let t26 = iota(x45);
		let t27 = splat(x44);
		let t28 = clt_r(t26, t27);
		t25 = t25 & t28;
		if !any(&t25) { break; }
		let t29: R<4>;
		let t30 = bits(&t25);
		if t30.count_ones() <= 2 {
			let mut t31 = [0u32; 16];
			let mut t32 = t30;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ic7474d6b40a5db1b(l, lid0, x38, x45.wrapping_add(j as u32));
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[8 + j] = (t34 >> 32) as u32;
			}
			t29 = regs4(t31);
		} else {
			t29 = i5b44927bd5e820af(l, lid0, t25, x38, x45);
		}
		let t35: R<2> = lo(t29);
		ia9e6a71d72176419(l, lid0, t25, x37, t35, &mut x41);
		let t36 = t25 & live;
		x45 = x45.wrapping_add(x31);
	}
	x42 = (x39.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x46 = 0u32;
	loop {
		if !(x46 < 8u32) { break; }
		let t37 = (x46 as u64).wrapping_mul(4u64) as usize / 4;
		x47 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x41[t37], x30, x31, shared);
		if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		} else {
			let t38 = iota(x30);
			let t39 = Z2;
			let t40 = ceq_r(t38, t39);
			let t41 = live & t40;
			{
				if any(&t41) { (x40.wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x46)) as u64) as usize) as *mut u64).write_unaligned((x47 as u64).wrapping_add(x42 as u64)); }
			}
		}
		let t42 = x46;
		x46 = x46.wrapping_add(1u32);
	}
}

/// `wv_xvalue`.
pub(super) unsafe fn i435ed35da3ed5d0f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = x1 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x3 = t1 & t0;
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = ix_on(live, t2);
	let t6 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t5, 256);
	let t7 = ix_on(live, t2);
	let t8 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t7, 256);
	let t9 = ix_on(live, t2);
	let t10 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t9, 256);
	let t11 = Z2;
	let t12 = i3440cf059c1b5924(l, lid0, live, t8, t10, t11);
	let t13: R<2> = lo(t12);
	let t14 = t6 + cat_w(t13, Z2);
	let t15 = lda_u32(t14, live);
	x4 = ieaf6e97408467cb1(l, lid0, live, t4, t15, x2);
	let t16 = ix_on(live, t2);
	let t17 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t16, 256);
	let t18 = ix_on(live, t2);
	let t19 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t18, 256);
	let t20 = id903ea0259d66032(l, lid0, live, t19, x4);
	x5 = i1a46d011370c78c3(l, lid0, live, t17, t20);
	let t21 = ix_on(live, t2);
	let t22 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t21, 256);
	let t23 = i781c451ddbdf025e(l, lid0, live, t22, x4);
	let t24 = splat(2u32);
	let t25 = ceq_r(t23, t24);
	let mut t26 = Z2;
	let t27 = live & t25;
	let t28 = live & !t25;
	if any(&t27) {
		let t29 = ix_on(t27, t2);
		let t30 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t29, 256);
		let t31: R<2>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = words4(t30);
			let t34 = words2(x5);
			let mut t35 = [0u32; 8];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t38 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t37, t34[j]);
				t35[j] = t38;
			}
			t31 = regs2(t35);
		} else {
			t31 = i2b2ca66abf4c9f9f(l, lid0, t27, t30, x0b.wrapping_add(208u64 as usize), x0i, x5);
		}
		t26 = bsl_r(t27, t31, t26);
	}
	{
		let t39 = splat(4294967295u32);
		t26 = bsl_r(t28, t39, t26);
	}
	x6 = t26;
	let t40 = splat(4294967295u32);
	let t41 = cne_r(x6, t40);
	let t42 = live & t41;
	if any(&t42) {
		let t43: R<4>;
		let t44 = bits(&t42);
		if t44.count_ones() <= 2 {
			let t45 = words2(x6);
			let mut t46 = [0u32; 16];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t49 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t48, t45[j]);
				let t50: u64 = t49 as usize as u64;
				t46[j] = t50 as u32;
				t46[8 + j] = (t50 >> 32) as u32;
			}
			t43 = regs4(t46);
		} else {
			t43 = i81cebc37b9e827ea(l, lid0, t42, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x6);
		}
		let t51 = ix_on(t42, t2);
		let t52 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t51, 256);
		let t53 = ix_on(t42, t2);
		let t54 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t53, 256);
		let t55 = ix_on(t42, t2);
		let t56 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t55, 256);
		let t57 = splat(4u32);
		let t58 = t57 + x2;
		let t59: R<2>;
		let t60 = bits(&t42);
		if t60.count_ones() <= 2 {
			let t61 = words4(t54);
			let t62 = words2(t56);
			let t63 = words2(t58);
			let mut t64 = [0u32; 8];
			let mut t65 = t60;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], t63[j]);
				t64[j] = t66;
			}
			t59 = regs2(t64);
		} else {
			t59 = i3440cf059c1b5924(l, lid0, t42, t54, t56, t58);
		}
		let t67: R<2> = lo(t59);
		let t68 = t52 + cat_w(t67, Z2);
		let t69 = lda_u32(t68, t42);
		let t70: R<4>;
		let t71 = bits(&t42);
		if t71.count_ones() <= 2 {
			let t72 = words4(t43);
			let t73 = words2(t69);
			let t74 = words2(x3);
			let mut t75 = [0u32; 16];
			let mut t76 = t71;
			while t76 != 0 {
				let j = t76.trailing_zeros() as usize;
				t76 &= t76 - 1;
				let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], t74[j]);
				let t78: u64 = t77 as u64;
				t75[j] = t78 as u32;
				t75[8 + j] = (t78 >> 32) as u32;
			}
			t70 = regs4(t75);
		} else {
			t70 = i1c5ec8f209decd30(l, lid0, t42, t43, t69, x3);
		}
		res = bsl_w(t42, t70, res);
		live = live & !t42;
	}
	if any(&live) {
		let t79 = ix_on(live, t2);
		let t80 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t79, 256);
		let t81 = ix_on(live, t2);
		let t82 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t81, 256);
		let t83 = ix_on(live, t2);
		let t84 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t83, 256);
		let t85: R<2>;
		let t86 = bits(&live);
		if t86.count_ones() <= 2 {
			let t87 = words4(t82);
			let t88 = words2(t84);
			let mut t89 = [0u32; 8];
			let mut t90 = t86;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
				t89[j] = t91;
			}
			t85 = regs2(t89);
		} else {
			t85 = i3440cf059c1b5924(l, lid0, live, t82, t84, t24);
		}
		let t92: R<2> = lo(t85);
		let t93 = t80 + cat_w(t92, Z2);
		x7 = lda_u32(t93, live);
		let t94 = ix_on(live, t2);
		let t95 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t94, 256);
		let t96: R<2>;
		let t97 = bits(&live);
		if t97.count_ones() <= 2 {
			let t98 = words4(t95);
			let t99 = words2(x4);
			let mut t100 = [0u32; 8];
			let mut t101 = t97;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, t99[j]);
				t100[j] = t102;
			}
			t96 = regs2(t100);
		} else {
			t96 = i781c451ddbdf025e(l, lid0, live, t95, x4);
		}
		let t103 = ceq_r(t96, t24);
		let t104 = live & t103;
		let mut t105: R<2> = t103;
		if any(&t104) {
			let t106 = ix_on(t104, t2);
			let t107 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t106, 256);
			let t108: R<2>;
			let t109 = bits(&t104);
			if t109.count_ones() <= 2 {
				let t110 = words4(t107);
				let t111 = words2(x4);
				let mut t112 = [0u32; 8];
				let mut t113 = t109;
				while t113 != 0 {
					let j = t113.trailing_zeros() as usize;
					t113 &= t113 - 1;
					let t114 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j]);
					t112[j] = if t114 { u32::MAX } else { 0 };
				}
				t108 = regs2(t112);
			} else {
				t108 = i263e13c2604cb973(l, lid0, t104, t107, x4);
			}
			t105 = bsl_r(t104, t108, t105);
		}
		let t115 = live & t105;
		{
			let t116: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
			x7 = bsl_r(t115, t116, x7);
		}
		let t117 = ix_on(live, t2);
		let t118 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t117, 256);
		let t119 = ix_on(live, t2);
		let t120 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t119, 256);
		let t121 = ix_on(live, t2);
		let t122 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t121, 256);
		let t123 = splat(4u32);
		let t124 = t123 + x2;
		let t125: R<2>;
		let t126 = bits(&live);
		if t126.count_ones() <= 2 {
			let t127 = words4(t120);
			let t128 = words2(t122);
			let t129 = words2(t124);
			let mut t130 = [0u32; 8];
			let mut t131 = t126;
			while t131 != 0 {
				let j = t131.trailing_zeros() as usize;
				t131 &= t131 - 1;
				let t132 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t127[8 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t128[j], t129[j]);
				t130[j] = t132;
			}
			t125 = regs2(t130);
		} else {
			t125 = i3440cf059c1b5924(l, lid0, live, t120, t122, t124);
		}
		let t133: R<2> = lo(t125);
		let t134 = t118 + cat_w(t133, Z2);
		x8 = lda_u32(t134, live);
		let t135 = ix_on(live, t2);
		let t136 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t135, 256);
		let t137: R<2>;
		let t138 = bits(&live);
		if t138.count_ones() <= 2 {
			let t139 = words4(t136);
			let t140 = words2(x5);
			let mut t141 = [0u32; 8];
			let mut t142 = t138;
			while t142 != 0 {
				let j = t142.trailing_zeros() as usize;
				t142 &= t142 - 1;
				let t143: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t144 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t143, t140[j]);
				t141[j] = t144;
			}
			t137 = regs2(t141);
		} else {
			t137 = ic60f8ba94bde5405(l, lid0, live, t136, x0b.wrapping_add(208u64 as usize), x0i, x5);
		}
		x9 = t137;
		let t145 = splat(2147483648u32);
		let t146 = x8 & t145;
		let t147 = cne_r(t146, t11);
		let t148 = cne_r(x9, t40);
		let t149 = t147 & t148;
		let t150 = live & t149;
		if any(&t150) {
			let t151: R<4>;
			let t152 = bits(&t150);
			if t152.count_ones() <= 2 {
				let t153 = words2(x9);
				let t154 = words2(x8);
				let t155 = words2(x3);
				let mut t156 = [0u32; 16];
				let mut t157 = t152;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t159 = idf54c48554557a98(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t158, t153[j], t154[j], t155[j]);
					let t160: u64 = t159 as u64;
					t156[j] = t160 as u32;
					t156[8 + j] = (t160 >> 32) as u32;
				}
				t151 = regs4(t156);
			} else {
				t151 = ic6334d2f2b0f6c88(l, lid0, t150, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x9, x8, x3);
			}
			res = bsl_w(t150, t151, res);
			live = live & !t150;
		}
		if any(&live) {
			let t161 = ix_on(live, t2);
			let t162 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t161, 256);
			let t163: R<2>;
			let t164 = bits(&live);
			if t164.count_ones() <= 2 {
				let t165 = words4(t162);
				let t166 = words2(x4);
				let mut t167 = [0u32; 8];
				let mut t168 = t164;
				while t168 != 0 {
					let j = t168.trailing_zeros() as usize;
					t168 &= t168 - 1;
					let t169 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j]);
					t167[j] = t169;
				}
				t163 = regs2(t167);
			} else {
				t163 = i781c451ddbdf025e(l, lid0, live, t162, x4);
			}
			let t170: R<2>;
			let t171 = bits(&live);
			if t171.count_ones() <= 2 {
				let t172 = words2(x5);
				let t173 = words2(t163);
				let t174 = words2(x7);
				let mut t175 = [0u32; 8];
				let mut t176 = t171;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t172[j], t173[j], t174[j] as i32);
					t175[j] = t177;
				}
				t170 = regs2(t175);
			} else {
				t170 = i60fd7db60c238969(l, lid0, live, x0b, x0i, x5, t163, x7);
			}
			x10 = t170;
			let t178 = ix_on(live, t2);
			let t179 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t178, 256);
			let t180 = i6e2f85dc8ec72c5e(l, lid0, live, x0b, x0i, t179, x5, x10, x8, x3);
			res = bsl_w(live, t180, res);
			live = live & !live;
		}
	}
	res
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i437f47d9818a894f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = ::rerail_reads::lanes::clif_rel_get(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x2), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(0u64)).0;
	res = t0 as i64;
	return res;
}

/// `phase_bloom_set`.
pub(super) unsafe fn i4385bfe9dd6262c0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let [mut x4, mut x5, mut x6, mut x9] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 472);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t6, 208);
	x5 = i5845be1e213cca04(l, lid0, live, t7, x4);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t8, 472);
	x6 = i33aa8659a4d99d71(l, lid0, live, t9);
	let t10 = ix_on(live, t5);
	let t11 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t10, 208);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t12, 472);
	let mut t14x = [0u32; 8];
	let mut t14y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
	for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
	let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
	x7 = i6b62c68e47dc3494(l, lid0, live, x2b.wrapping_add(232u64 as usize), x2i, t11, x5, t15);
	x8 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_bloom_mask(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x7)))));
	let t16 = ix_on(live, t5);
	let t17 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t16, 208);
	let t18 = x4 * x6;
	let t19 = shr64(x7, 32u64 as u32);
	let t20: R<2> = lo(t19);
	let t21 = splat(1u32);
	let t22 = x6 - t21;
	let t23 = t20 & t22;
	let t24 = t18 + t23;
	x9 = i90030c83b6b4079c(l, lid0, live, x1, t17, x6, t24);
	let t25: R<2> = lo(x8);
	let t26 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_or(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x1 as usize, ::rerail_ukl_lanes::of32::<u32, 8>(words2(x9))), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t25)))));
	let t27 = shr64(x8, 32u64 as u32);
	let t28: R<2> = lo(t27);
	let t29 = Z2;
	let t30 = cne_r(t28, t29);
	let t31 = live & t30;
	{
		let t32 = shr64(x8, 32u64 as u32);
		let t33: R<2> = lo(t32);
		let t34 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_or(::rerail_ukl_lanes::of_mask::<8>(words2(t31)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x1.wrapping_add(4u64 as usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(words2(x9))), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t33)))));
	}
}

/// `shape_ix_col`.
#[inline]
pub(super) unsafe fn i439450e6d7138323(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)).wrapping_add(8u32).wrapping_add(x2) as u64) as usize) as *const u8).read_unaligned() as u32;
	return res;
}

/// `drop_parts_header_inner`.
pub(super) unsafe fn i43d12a0d374711fa(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t12, t13);
			let t14 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i441a5cb01cb9efbd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ie4baf5f2840eeaa3(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i31f277cb8ee6b3ec(l, lid0, live, x0b, x0i, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i442736a7501b38d7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = x1;
		return res;
	}
	let t3 = splat(1u32);
	let t4 = ceq_r(x0, t3);
	let t5 = t4 & live;
	if any(&t5) {
		res = sar64(x1, 18i64 as u32);
		return res;
	}
	let t6 = splat(2u32);
	let t7 = ceq_r(x0, t6);
	let t8 = t7 & live;
	if any(&t8) {
		res = x1 & splat64(x3 as u64);
		return res;
	}
	let t9 = splat(3u32);
	let t10 = ceq_r(x0, t9);
	let t11 = t10 & live;
	if any(&t11) {
		res = x1 - x2;
		return res;
	}
	let t12 = splat(4u32);
	let t13 = ceq_r(x0, t12);
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = sar64(x1, 18i64 as u32);
		let t16 = sar64(x2, 18i64 as u32);
		res = t15 - t16;
		return res;
	}
	let t17 = x1 & splat64(x3 as u64);
	let t18 = x2 & splat64(x3 as u64);
	res = t17 - t18;
	return res;
}

/// `consolidate_encsum_items_inner`.
pub(super) unsafe fn i4434ce1b8507b308(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i507b3f4e4bd99ce3(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i507b3f4e4bd99ce3(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `by_cols`.
pub(super) unsafe fn i446eb0a78e9d053c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i9979b73d1746b66f(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i9979b73d1746b66f(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7 = t0 & t6;
		{
			let t8 = lt64s(x4, x5);
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = clt_r(x1, x2);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `wv_fits`.
pub(super) unsafe fn i44bda0fda6109b7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x7 = i64766a7a4af7cd88(l, lid0, live, t0, x5);
	let t1 = splat64(x0 as usize as u64);
	x8 = icbe997ebadc373c4(l, lid0, live, t1, x5);
	let t2 = i2ac29d366b7e7b98(l, lid0, live, x1, x7, x6);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t6 = live;
		loop {
			let t7 = splat(x9);
			let t8 = clt_r(t7, x8);
			t6 = t6 & t8;
			if !any(&t6) { break; }
			let mut t9 = Z2;
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = words2(x5);
				let mut t13 = [0u32; 8];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x9);
					t13[j] = t15;
				}
				t10 = regs2(t13);
			} else {
				let t16 = splat(x9);
				t10 = ia1359a0fdae0f49b(l, lid0, t6, x5, t16);
			}
			x10 = t10;
			let t17 = ix_on(t6, x10);
			let t18 = ld_u32(x0 as *const u8, t17, 1);
			let t19 = splat(3u32);
			let t20 = ceq_r(t18, t19);
			let t21 = t6 & t20;
			if any(&t21) {
				let t22: R<4>;
				let t23 = bits(&t21);
				if t23.count_ones() <= 2 {
					let t24 = words4(x1);
					let t25 = words4(x2);
					let t26 = words2(x7);
					let t27 = words2(x6);
					let mut t28 = [0u32; 16];
					let mut t29 = t23;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = if30327ed8a1369aa(l, lid0, splat(u32::MAX), x0, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, ((t25[8 + j] as u64) << 32 | t25[j] as u64) as i64, t26[j], t27[j], x9);
						t28[j] = vgetq_lane_u32::<0>(t30[0]);
						t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
					}
					t22 = regs4(t28);
				} else {
					let t31 = splat(x9);
					t22 = i1054e3d944f18884(l, lid0, t21, x0, x1, x2, x7, x6, t31);
				}
				let t32 = splat(4u32);
				let t33 = x10 + t32;
				let t34 = ix_on(t21, t33);
				let t35 = ld_u32(x0 as *const u8, t34, 1);
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(t35[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t37 = splat(255u32);
				let t38 = t36 & t37;
				let t39: R<4>;
				let t40 = bits(&t21);
				if t40.count_ones() <= 2 {
					let t41 = words4(x1);
					let t42 = words4(x2);
					let t43 = words2(x7);
					let t44 = words2(x6);
					let t45 = words2(t38);
					let mut t46 = [0u32; 16];
					let mut t47 = t40;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = if30327ed8a1369aa(l, lid0, splat(u32::MAX), x0, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, t43[j], t44[j], t45[j]);
						t46[j] = vgetq_lane_u32::<0>(t48[0]);
						t46[8 + j] = vgetq_lane_u32::<0>(t48[2]);
					}
					t39 = regs4(t46);
				} else {
					t39 = i1054e3d944f18884(l, lid0, t21, x0, x1, x2, x7, x6, t38);
				}
				let t49 = ne64(t22, t39);
				let t50 = t21 & t49;
				{
					let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t50, t51, res);
					live = live & !t50;
				}
				let t52: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t21[r], live[r]), t9[r])));
				if any(&t52) {
					t9 = t9 | t52;
				}
			}
			let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
			if any(&t53) {
				let t54: R<2>;
				let t55 = bits(&t53);
				if t55.count_ones() <= 2 {
					let t56 = words2(x10);
					let mut t57 = [0u32; 8];
					let mut t58 = t55;
					while t58 != 0 {
						let j = t58.trailing_zeros() as usize;
						t58 &= t58 - 1;
						let t59 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t56[j]);
						t57[j] = if t59 { u32::MAX } else { 0 };
					}
					t54 = regs2(t57);
				} else {
					let t60 = splat64(x0 as usize as u64);
					t54 = i6fc59f1b4ef46230(l, lid0, t53, t60, x10);
				}
				let t61 = t53 & t54;
				let mut t62: R<2> = t54;
				if any(&t61) {
					let t63: R<4>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let t65 = words4(x1);
						let t66 = words4(x2);
						let t67 = words2(x7);
						let t68 = words2(x6);
						let mut t69 = [0u32; 16];
						let mut t70 = t64;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							let t71 = if30327ed8a1369aa(l, lid0, splat(u32::MAX), x0, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, t67[j], t68[j], x9);
							t69[j] = vgetq_lane_u32::<0>(t71[0]);
							t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
						}
						t63 = regs4(t69);
					} else {
						let t72 = splat(x9);
						t63 = i1054e3d944f18884(l, lid0, t61, x0, x1, x2, x7, x6, t72);
					}
					let t73: R<4>;
					let t74 = bits(&t61);
					if t74.count_ones() <= 2 {
						let t75 = words4(x1);
						let t76 = words4(x2);
						let t77 = words2(x10);
						let mut t78 = [0u32; 16];
						let mut t79 = t74;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x0, ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, ((t76[8 + j] as u64) << 32 | t76[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t77[j]);
							t78[j] = vgetq_lane_u32::<0>(t80[0]);
							t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
						}
						t73 = regs4(t78);
					} else {
						let t81 = iota(x4);
						t73 = i0c496610dc9415f0(l, lid0, t61, x0, x1, x2, x3, t81, x10);
					}
					let t82 = ne64(t63, t73);
					t62 = bsl_r(t61, t82, t62);
				}
				let t83 = t53 & t62;
				{
					let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t83, t84, res);
					live = live & !t83;
				}
			}
			let t85 = t6 & live;
			let t86 = x9;
			x9 = x9.wrapping_add(1u32);
			t6 = t6 & live;
		}
		if any(&live) {
			let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t87, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_end_few`.
pub(super) unsafe fn i44c51db0b731a15a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ica40f2af5d38ade3(l, lid0, live, x1);
	x6 = ica40f2af5d38ade3(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1 = x5 & t0;
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = t1 & t3;
		let t4 = live & x6;
		let mut t5: R<2> = x6;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i19fcaa672e9c3893(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15 = live & x5;
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = words4(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<2> = lo(t20);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words2(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<2>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = words4(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ib6c1b771b1ad202b(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = regs2(t28);
		} else {
			t25 = i2aa2da3c20e2ba1b(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31 = live & !x5;
	if any(&t31) {
		let t32 = t31 & x6;
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id84be3b65dfadb76(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i3a1a25bfe640ff6e(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i3a1a25bfe640ff6e(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<2>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = words4(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = if6c7a2819ea0f3a3(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = regs2(t45);
			} else {
				t42 = i8fbc4e42f8addce4(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48 = t31 & !x6;
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i7d8b1704d682291d(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i40b0f1eaa21b0e10(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i40b0f1eaa21b0e10(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = words4(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					i40b0f1eaa21b0e10(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i3304e30e920ee65e(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i994006b7f41d1245(l, lid0, t48, x0);
			}
		}
	}
}

/// `wv_list`.
pub(super) unsafe fn i44c9d32aa4862b75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x2;
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3 = t2 + t1;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `span_set`.
pub(super) unsafe fn i44cba45c1a449cc7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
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

/// `clif_rel_group_row`.
pub(super) unsafe fn i45359ba2581b44fa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z2; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = x8 * t2;
	let t3 = splat(x10);
	x12 = t3 + x11;
	x13 = x5;
	let t4 = splat(120u32);
	x14 = x13 * t4;
	x15 = x12 + x14;
	let t5 = splat(40u32);
	let t6 = x15 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = x15 + t5;
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = x18 & t9;
	let t10 = splat(4u32);
	x20 = x17 * t10;
	x21 = x19 + x20;
	x22 = x6;
	x23 = x22 * t10;
	x24 = x21 + x23;
	let t11: R<2> = lo(x24);
	let t12 = x0 + cat_w(t11, Z2);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `merge_header_inner`.
pub(super) unsafe fn i4571e78b5f1fea07(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t12, arg2.wrapping_add(8usize), 1u32);
	}
}

/// `wave_join_scan_items_inner`.
pub(super) unsafe fn i457984d44e0df3d1(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i1cd410826e794ddb(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i1cd410826e794ddb(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `delta_runs_shape_like`.
pub(super) unsafe fn i45fa684c90fd0cc6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn i46df28a0fb9497f9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

