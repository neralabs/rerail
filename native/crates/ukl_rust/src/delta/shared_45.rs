//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_header_items_inner`.
pub(super) unsafe fn if7b649f8d1b8e5ad(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = i3fc474db5f34c740(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i3fc474db5f34c740(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `consolidate_segments_items_n`.
pub(super) unsafe fn if83592374da08949(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_204);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_204;
	return res;
}

/// `wave_join_write_items_inner`.
pub(super) unsafe fn if8503204955d2cf0(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = i11d24e6fb9d5f9a6(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i11d24e6fb9d5f9a6(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `keys_of`.
pub(super) unsafe fn if85a690812588ab6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 216]; 8] {
	let mut x1 = [[0u8; 216]; 8];
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 216]; 8] = [[0u8; 216]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 216));
	x2 = ia3b1b984ff61bdd8(l, lid0, live, x0b, x0i);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t4, 208);
	let t6 = t5 + splat64(24u64);
	x3 = lda_u32(t6, live);
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(x5);
		let t9 = clt_r(t8, x3);
		t7 = t7 & t9;
		if !any(&t7) { break; }
		let mut t10 = Z2;
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t11, 208);
		let t13: R<2>;
		let t14 = bits(&t7);
		if t14.count_ones() <= 2 {
			let t15 = words4(t12);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x5);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			t13 = ie9863a6d6cb49d5e(l, lid0, t7, t12, x5);
		}
		let t19 = splat(8u32);
		let t20 = cne_r(t13, t19);
		let t21 = t7 & t20;
		if any(&t21) {
			t10 = t10 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any(&t22) {
			let t23 = ix_on(t22, t3);
			let t24 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t23, 208);
			let t25 = ix_on(t22, t1);
			let t26 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t25, 216);
			let t27: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t28: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			let t32: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t26[r])));
			let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t26[r])));
			let t34 = cat_w(t32, t33);
			let t35 = t31 + t34;
			let t36: R<2>;
			let t37 = bits(&t22);
			if t37.count_ones() <= 2 {
				let t38 = words4(t24);
				let t39 = words4(t35);
				let mut t40 = [0u32; 8];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i0b6ba7e4077188ea(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x5, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8);
					t40[j] = t42;
				}
				t36 = regs2(t40);
			} else {
				t36 = ieb7c7d5648b11926(l, lid0, t22, t24, x5, t35);
			}
			x6 = t36;
			x7 = ceq_r(x6, x2);
			x8 = 0u32;
			let mut t43 = t22;
			loop {
				let t44 = splat(x8);
				let t45 = clt_r(t44, x6);
				let t46 = t45 & x7;
				t43 = t43 & t46;
				if !any(&t43) { break; }
				let t47 = ix_on(t43, t1);
				let t48 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t47, 216);
				let t49: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
				let t50: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
				let t51 = cat_w(lo(t49), lo(t50));
				let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t51;
				let t53 = cat_w(lo(t52), hi(t52));
				let t54: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t48[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t48[r])));
				let t56 = cat_w(t54, t55);
				let t57 = t53 + t56;
				let t58 = t57 + splat64((x8 as u64).wrapping_mul(4u64));
				let t59 = lda_u32(t58, t43);
				let t60 = splat(x8);
				let t61 = ceq_r(t59, t60);
				x7 = bsl_r(t43, t61, x7);
				let t62 = t43 & live;
				let t63 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t64 = x4 | x7;
			x4 = bsl_r(t22, t64, x4);
			let t65 = ix_on(t22, t1);
			let t66 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t65, 216);
			let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t69 = cat_w(lo(t67), lo(t68));
			let t70 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t69;
			let t71 = cat_w(lo(t70), hi(t70));
			let t72: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t66[r])));
			let t73: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t66[r])));
			let t74 = cat_w(t72, t73);
			let t75 = t71 + t74;
			sta_u32(t75, t22, t19);
			let t76 = ix_on(t22, t1);
			let t77 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t76, 216);
			let t78 = t77;
			let t79 = splat(1u32);
			let t80 = t77 + t79;
			let t81 = words2(t1);
			stj_u32(t22, t80, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 216));
			let t82: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t83: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t84 = cat_w(lo(t82), lo(t83));
			let t85 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t84;
			let t86 = cat_w(lo(t85), hi(t85));
			let t87: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t78[r])));
			let t88: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t78[r])));
			let t89 = cat_w(t87, t88);
			let t90 = t86 + t89;
			sta_u32(t90, t22, x6);
		}
		let t91 = t7 & live;
		let t92 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t93 = splat(8u32);
	let t94 = cle_r(x2, t93);
	let t95 = !x4;
	let t96 = t94 & t95;
	let t97 = live & t96;
	if any(&t97) {
		x9 = 0u32;
		let mut t98 = t97;
		loop {
			let t99 = splat(x9);
			let t100 = clt_r(t99, x2);
			t98 = t98 & t100;
			if !any(&t98) { break; }
			let t101 = ix_on(t98, t1);
			let t102 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t101, 216);
			let t103: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t104: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t105 = cat_w(lo(t103), lo(t104));
			let t106 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t105;
			let t107 = cat_w(lo(t106), hi(t106));
			let t108: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t102[r])));
			let t109: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t102[r])));
			let t110 = cat_w(t108, t109);
			let t111 = t107 + t110;
			let t112 = t111 + splat64((x9 as u64).wrapping_mul(4u64));
			let t113 = splat(x9);
			sta_u32(t112, t98, t113);
			let t114 = t98 & live;
			let t115 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t116 = ix_on(t97, t1);
		let t117 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t116, 216);
		let t118: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
		let t119: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
		let t120 = cat_w(lo(t118), lo(t119));
		let t121 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t120;
		let t122 = cat_w(lo(t121), hi(t121));
		let t123: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t117[r])));
		let t124: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t117[r])));
		let t125 = cat_w(t123, t124);
		let t126 = t122 + t125;
		sta_u32(t126, t97, t93);
		let t127 = ix_on(t97, t1);
		let t128 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t127, 216);
		let t129 = t128;
		let t130 = splat(1u32);
		let t131 = t128 + t130;
		let t132 = words2(t1);
		stj_u32(t97, t131, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t132[j] as usize * 216));
		let t133: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
		let t134: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
		let t135 = cat_w(lo(t133), lo(t134));
		let t136 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t135;
		let t137 = cat_w(lo(t136), hi(t136));
		let t138: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t129[r])));
		let t139: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t129[r])));
		let t140 = cat_w(t138, t139);
		let t141 = t137 + t140;
		sta_u32(t141, t97, x2);
	}
	let t142 = ix_on(live, t1);
	let t143 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t142, 216);
	let t144 = words2(t1);
	stj_u32(live, t143, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as *mut u8).add(t144[j] as usize * 216));
	x10 = 0u32;
	let mut t145 = live;
	loop {
		let t146 = splat(x10);
		let t147 = clt_r(t146, x3);
		t145 = t145 & t147;
		if !any(&t145) { break; }
		let mut t148 = Z2;
		let t149 = ix_on(t145, t3);
		let t150 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t149, 208);
		let t151: R<2>;
		let t152 = bits(&t145);
		if t152.count_ones() <= 2 {
			let t153 = words4(t150);
			let mut t154 = [0u32; 8];
			let mut t155 = t152;
			while t155 != 0 {
				let j = t155.trailing_zeros() as usize;
				t155 &= t155 - 1;
				let t156 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, x10);
				t154[j] = t156;
			}
			t151 = regs2(t154);
		} else {
			t151 = ie9863a6d6cb49d5e(l, lid0, t145, t150, x10);
		}
		x11 = t151;
		let t157 = splat(1u32);
		let t158 = x11 & t157;
		let t159 = ceq_r(t158, t0);
		let t160 = t145 & t159;
		if any(&t160) {
			t148 = t148 | t160;
		}
		let t161: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t145[r], live[r]), t148[r])));
		if any(&t161) {
			let t162 = ix_on(t161, t1);
			let t163 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t162, 216);
			let t164: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t165: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t166 = cat_w(lo(t164), lo(t165));
			let t167 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t166;
			let t168 = cat_w(lo(t167), hi(t167));
			let t169: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t163[r])));
			let t170: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t163[r])));
			let t171 = cat_w(t169, t170);
			let t172 = t168 + t171;
			sta_u32(t172, t161, x11);
			let t173 = ix_on(t161, t3);
			let t174 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t173, 208);
			let t175 = ix_on(t161, t1);
			let t176 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t175, 216);
			let t177: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t178: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t179 = cat_w(lo(t177), lo(t178));
			let t180 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t179;
			let t181 = cat_w(lo(t180), hi(t180));
			let t182: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t176[r])));
			let t183: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t176[r])));
			let t184 = cat_w(t182, t183);
			let t185 = t181 + t184;
			let t186: R<2>;
			let t187 = bits(&t161);
			if t187.count_ones() <= 2 {
				let t188 = words4(t174);
				let t189 = words4(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t187;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = i0b6ba7e4077188ea(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8, x10, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t186 = regs2(t190);
			} else {
				t186 = ieb7c7d5648b11926(l, lid0, t161, t174, x10, t185);
			}
			let t193 = ix_on(t161, t1);
			let t194 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t193, 216);
			let t195: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(216))));
			let t196: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(216))));
			let t197 = cat_w(lo(t195), lo(t196));
			let t198 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t197;
			let t199 = cat_w(lo(t198), hi(t198));
			let t200: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t194[r])));
			let t201: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t194[r])));
			let t202 = cat_w(t200, t201);
			let t203 = t199 + t202;
			sta_u32(t203, t161, t186);
			let t204 = ix_on(t161, t1);
			let t205 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t204, 216);
			let t206 = t205;
			let t207 = t205 + t157;
			let t208 = words2(t1);
			stj_u32(t161, t207, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t208[j] as usize * 216));
		}
		let t209 = t145 & live;
		let t210 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t211 = words2(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t211[j] as usize * 216));
	x12 = 0u32;
	let mut t212 = live;
	loop {
		let t213 = splat(x12);
		let t214 = clt_r(t213, x3);
		t212 = t212 & t214;
		if !any(&t212) { break; }
		let t215 = ix_on(t212, t1);
		let t216 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t215, 216);
		let t217 = ix_on(t212, t3);
		let t218 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t217, 208);
		let t219 = t218 + splat64(12u64);
		let t220 = lda_u32(t219, t212);
		let t221 = cne_r(t220, t0);
		let t222 = t212 & t221;
		let mut t223: R<2> = t221;
		if any(&t222) {
			let t224 = ix_on(t222, t3);
			let t225 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t224, 208);
			let t226: R<2>;
			let t227 = bits(&t222);
			if t227.count_ones() <= 2 {
				let t228 = words4(t225);
				let mut t229 = [0u32; 8];
				let mut t230 = t227;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t228[8 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, x12);
					t229[j] = t231;
				}
				t226 = regs2(t229);
			} else {
				t226 = ie9863a6d6cb49d5e(l, lid0, t222, t225, x12);
			}
			let t232 = splat(32u32);
			let t233 = ceq_r(t226, t232);
			t223 = bsl_r(t222, t233, t223);
		}
		let mut t234 = Z2;
		let t235 = t212 & t223;
		let t236 = t212 & !t223;
		{
			let t237 = splat(1u32);
			t234 = bsl_r(t235, t237, t234);
		}
		{
			t234 = bsl_r(t236, t0, t234);
		}
		let t238 = t216 + t234;
		let t239 = words2(t1);
		stj_u32(t212, t238, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t239[j] as usize * 216));
		let t240 = t212 & live;
		let t241 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t242 = ix_on(live, t1);
	let t243 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t242, 216);
	let t244 = ix_on(live, t3);
	let t245 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t244, 208);
	let t246 = t245 + splat64(12u64);
	let t247 = lda_u32(t246, live);
	let t248 = splat(3u32);
	let t249 = ceq_r(t247, t248);
	let mut t250 = Z2;
	let t251 = live & t249;
	let t252 = live & !t249;
	{
		t250 = bsl_r(t251, x2, t250);
	}
	{
		t250 = bsl_r(t252, t0, t250);
	}
	let t253 = t243 + t250;
	let t254 = words2(t1);
	stj_u32(live, t253, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t254[j] as usize * 216));
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)) as *const [u8; 216]).read_unaligned(); } }
	return res;
}

/// `tot_b`.
#[inline]
pub(super) unsafe fn if8cd1d344a5c367a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `i128_min`.
#[inline]
pub(super) unsafe fn if8cf5903955962d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = id9ca17cde85251c6(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = i9a4372d8cb3d8956(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `sk_group_remove`.
pub(super) unsafe fn if8e233c53f53850f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, shared: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x13 = Z4;
	let mut live = splat(u32::MAX);
	x9 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x3, x4);
	if ((x9) == (0u32)) {
		return;
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) != (3u64)) {
		if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
		} else {
			let t0 = iota(x6);
			let t1 = Z2;
			let t2 = ceq_r(t0, t1);
			let t3 = live & t2;
			if any(&t3) {
				ibdaa1fccaa45727e(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		return;
	}
	x10 = (x0 as *const u64).read_unaligned();
	let t4: u32;
	if ((x10) < (((x9) as u64))) {
		t4 = x10 as u32;
	} else {
		t4 = x9;
	}
	x11 = t4;
	x12 = x6;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7 = clt_r(t5, t6);
		if !all(&t7) { break; }
		let t8 = splat64(x3 as usize as u64);
		let t9 = splat(x4);
		let t10 = splat(1u32);
		let t11 = i1a22eb798aeb1b95(l, lid0, splat(u32::MAX), t8, t9, t5, t10);
		let t12: R<2> = lo(t11);
		let t13 = splat(x2);
		let t14 = splat(x5);
		let t15 = i0c6e1894267199c5(l, lid0, splat(u32::MAX), x1, t13, t12, t14);
		x13 = i240da1b3e1e8dac1(l, lid0, splat(u32::MAX), t15);
		let t16 = ice2ec0769c6f4f4a(l, lid0, splat(u32::MAX), x13);
		let t17 = i9d70ab63abee4082(l, lid0, splat(u32::MAX), x13);
		let t18: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t17[r])))));
		id0ad24a6b4604a55(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t16, t18);
		let t19 = id3920262b53e903a(l, lid0, splat(u32::MAX), x13);
		let t20 = i8b3aaeb0fcce181b(l, lid0, splat(u32::MAX), x13);
		let t21 = ib0878767ac240d2f(l, lid0, splat(u32::MAX), t19, t20);
		i1eb8b94f5fe9f9c6(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t21);
		x12 = x12.wrapping_add(x7);
	}
	let mut t22 = live;
	loop {
		let t23 = iota(x12);
		let t24 = splat(x11);
		let t25 = clt_r(t23, t24);
		t22 = t22 & t25;
		if !any(&t22) { break; }
		let t26: R<4>;
		let t27 = bits(&t22);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i5fe2aa3bcc5367a4(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = regs4(t28);
		} else {
			let t32 = splat64(x3 as usize as u64);
			let t33 = splat(x4);
			let t34 = splat(1u32);
			t26 = i1a22eb798aeb1b95(l, lid0, t22, t32, t33, t23, t34);
		}
		let t35: R<2> = lo(t26);
		let t36 = splat(x2);
		let t37 = splat(x5);
		let t38 = i0c6e1894267199c5(l, lid0, t22, x1, t36, t35, t37);
		let t39: R<4>;
		let t40 = bits(&t22);
		if t40.count_ones() <= 2 {
			let t41 = words4(t38);
			let mut t42 = [0u32; 16];
			let mut t43 = t40;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i2c61b7b98c6eebd7(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as i64);
				let t45: u64 = t44;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t39 = regs4(t42);
		} else {
			t39 = i240da1b3e1e8dac1(l, lid0, t22, t38);
		}
		x13 = t39;
		let t46: R<2>;
		let t47 = bits(&t22);
		if t47.count_ones() <= 2 {
			let t48 = words4(x13);
			let mut t49 = [0u32; 8];
			let mut t50 = t47;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = if13626cb31185d47(l, lid0, splat(u32::MAX), (t48[8 + j] as u64) << 32 | t48[j] as u64);
				t49[j] = t51;
			}
			t46 = regs2(t49);
		} else {
			t46 = ice2ec0769c6f4f4a(l, lid0, t22, x13);
		}
		let t52: R<2>;
		let t53 = bits(&t22);
		if t53.count_ones() <= 2 {
			let t54 = words4(x13);
			let mut t55 = [0u32; 8];
			let mut t56 = t53;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i64c2240d64edb36c(l, lid0, splat(u32::MAX), (t54[8 + j] as u64) << 32 | t54[j] as u64);
				t55[j] = t57 as u32;
			}
			t52 = regs2(t55);
		} else {
			t52 = i9d70ab63abee4082(l, lid0, t22, x13);
		}
		let t58: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t52[r])))));
		id0ad24a6b4604a55(l, lid0, t22, x0.wrapping_add(336usize), t46, t58);
		let t59: R<2>;
		let t60 = bits(&t22);
		if t60.count_ones() <= 2 {
			let t61 = words4(x13);
			let mut t62 = [0u32; 8];
			let mut t63 = t60;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = i9c95cad1ff42e2de(l, lid0, splat(u32::MAX), (t61[8 + j] as u64) << 32 | t61[j] as u64);
				t62[j] = t64;
			}
			t59 = regs2(t62);
		} else {
			t59 = id3920262b53e903a(l, lid0, t22, x13);
		}
		let t65: R<2>;
		let t66 = bits(&t22);
		if t66.count_ones() <= 2 {
			let t67 = words4(x13);
			let mut t68 = [0u32; 8];
			let mut t69 = t66;
			while t69 != 0 {
				let j = t69.trailing_zeros() as usize;
				t69 &= t69 - 1;
				let t70 = i57e3d928ef3cb995(l, lid0, splat(u32::MAX), (t67[8 + j] as u64) << 32 | t67[j] as u64);
				t68[j] = t70;
			}
			t65 = regs2(t68);
		} else {
			t65 = i8b3aaeb0fcce181b(l, lid0, t22, x13);
		}
		let t71: R<2>;
		let t72 = bits(&t22);
		if t72.count_ones() <= 2 {
			let t73 = words2(t59);
			let t74 = words2(t65);
			let mut t75 = [0u32; 8];
			let mut t76 = t72;
			while t76 != 0 {
				let j = t76.trailing_zeros() as usize;
				t76 &= t76 - 1;
				let t77 = i1e17bc04b79df553(l, lid0, splat(u32::MAX), t73[j], t74[j]);
				t75[j] = t77;
			}
			t71 = regs2(t75);
		} else {
			t71 = ib0878767ac240d2f(l, lid0, t22, t59, t65);
		}
		i1eb8b94f5fe9f9c6(l, lid0, t22, x0.wrapping_add(51536usize), t71);
		let t78 = t22 & live;
		x12 = x12.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t79 = iota(x6);
		let t80 = Z2;
		let t81 = ceq_r(t79, t80);
		let t82 = live & t81;
		{
			if any(&t82) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t83 = iota(x14);
			let t84 = splat(256u32);
			let t85 = clt_r(t83, t84);
			if !all(&t85) { break; }
			let t86 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t87 = vmovl_u8(vld1_u8(t86.add(0)));
			let t88: R<2> = R([vmovl_u16(vget_low_u16(t87)), vmovl_u16(vget_high_u16(t87))]);
			let t89 = splat(32u32);
			let t90 = cle_r(t88, t89);
			if any(&t90) {
				let t91 = i8023114378e37f59(l, lid0, t90, x0, t83);
				let t92 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t90) {
					stjf_u8(t91, |j| (t92 as *mut u8).add(j));
				} else {
					stj_u8(t90, t91, |j| (t92 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t93 = live;
		loop {
			let t94 = iota(x14);
			let t95 = splat(256u32);
			let t96 = clt_r(t94, t95);
			t93 = t93 & t96;
			if !any(&t93) { break; }
			let t97 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t98: R<2>;
			if all(&t93) {
				let t99 = vmovl_u8(vld1_u8(t97.add(0)));
				t98 = R([vmovl_u16(vget_low_u16(t99)), vmovl_u16(vget_high_u16(t99))]);
			} else {
				let t100 = ix_on(t93, t94);
				t98 = ld_u8(x0.wrapping_add(80usize) as *const u8, t100, 1);
			}
			let t101 = splat(32u32);
			let t102 = cle_r(t98, t101);
			let t103 = t93 & t102;
			if any(&t103) {
				let t104 = i8023114378e37f59(l, lid0, t103, x0, t94);
				let t105 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t103) {
					stjf_u8(t104, |j| (t105 as *mut u8).add(j));
				} else {
					stj_u8(t103, t104, |j| (t105 as *mut u8).add(j) as *mut u8);
				}
			}
			let t106 = t93 & live;
			x14 = x14.wrapping_add(x7);
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
}

/// `delta_runs_cap`.
pub(super) unsafe fn if90636a8eaa64427(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = if4bac6e5356afdfa(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

/// `cache_open_open_inner`.
pub(super) unsafe fn if94dd9b3074c3b3e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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

/// `delta_wide_grid`.
pub(super) unsafe fn ifa39a623ee81741a(l: &Launch, lid0: u32, meter: *mut u32, ph: &PhaseP) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i1ddf5a1cd96fcad3(l, lid0, meter, ph);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < ph.w) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add(((meter as *const u8).wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul(ph.k)) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add(ph.w) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `runs_diff`.
pub(super) unsafe fn ifacfe88e986da88e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i8006879acec03897(l, lid0, live, x0, x1, x2);
}

/// `atom_hash`.
pub(super) unsafe fn ifafc7fa70d3a8696(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z2;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = ia0861403ac409a4e(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t2 = t2 & t7;
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t15 = splat(8u32);
			let t16 = t15 * t14;
			let t17: R<2> = lo(t13);
			let t18: R<2> = lo(t16);
			let t19 = shlv64(cat_w(t17, Z2), t18);
			let t20 = x2 | t19;
			x2 = bsl_w(t8, t20, x2);
			let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = t8 & t23;
			{
				let t25: R<4>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words4(x2);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i9cab22b0d99566d3(l, lid0, splat(u32::MAX), (t27[8 + j] as u64) << 32 | t27[j] as u64, (t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t32: u64 = t31;
						t29[j] = t32 as u32;
						t29[8 + j] = (t32 >> 32) as u32;
					}
					t25 = regs4(t29);
				} else {
					t25 = ideda5aa3b0d0b4c7(l, lid0, t24, x1, x2);
				}
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t33 = t8 & live;
			let t34 = x7;
			x7 = x7.wrapping_add(1u32);
			let t35 = x6;
			x6 = x6 - t33;
		}
	}
	let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t37 = cne_r(t36, t1);
	let t38 = live & t37;
	{
		let t39: R<4>;
		let t40 = bits(&t38);
		if t40.count_ones() <= 2 {
			let t41 = words4(x1);
			let t42 = words4(x2);
			let mut t43 = [0u32; 16];
			let mut t44 = t40;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i9cab22b0d99566d3(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64, (t42[8 + j] as u64) << 32 | t42[j] as u64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t39 = regs4(t43);
		} else {
			t39 = ideda5aa3b0d0b4c7(l, lid0, t38, x1, x2);
		}
		x1 = bsl_w(t38, t39, x1);
	}
	let t47 = cat_w(lo(x6), Z2);
	res = ideda5aa3b0d0b4c7(l, lid0, live, x1, t47);
	return res;
}

/// `st_view`.
#[inline]
pub(super) unsafe fn ifb066e14d7cc12e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn ifb423fb7edb26399(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = iee1228490d4cde80(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iee1228490d4cde80(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `own_live`.
pub(super) unsafe fn ifb4ed03906220a42(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i652b8b94ba9d691d(l, lid0, live, x3, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i8bbeb252e1d657a5(l, lid0, live, x3, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = i35433d4f0890e285(l, lid0, t4, x0, x6);
			let t7 = i2a527884e045eba2(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `wave_filter_write_items_n`.
#[inline]
pub(super) unsafe fn ifb829963762a4ac0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_row_hash`.
pub(super) unsafe fn ifbafa4cf4545f178(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x10 = t0 ^ x9;
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<2>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = words2(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = regs2(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = icbe997ebadc373c4(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10 = clt_r(t9, t2);
		t1 = t1 & t10;
		if !any(&t1) { break; }
		x12 = i0961616a02e150d0(l, lid0, t1, x0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<2> = lo(x12);
		let t12 = x10 ^ t11;
		let t13 = splat(2246822519u32);
		let t14 = t12 * t13;
		x10 = bsl_r(t1, t14, x10);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<2> = lo(t15);
		let t17 = x10 ^ t16;
		let t18 = splat(3266489917u32);
		let t19 = t17 * t18;
		x10 = bsl_r(t1, t19, x10);
		let t20 = t1 & live;
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x10 ^ t22;
	return res;
}

/// `sk_page_remove`.
pub(super) unsafe fn ifbf9035fa4b2c381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z4;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_w(t10, x2_w, t9);
		}
		{
			t9 = bsl_w(t11, x4, t9);
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = words4(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z2;
			let t24 = words2(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<2> = lo(x2_w);
			let t26 = t23 - t25;
			let t27 = words2(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z2;
			let t31 = words2(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z2;
			let t33 = ceq_r(t30, t32);
			let t34 = live & t33;
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `wv_fits`.
pub(super) unsafe fn ifc746194a0baedc8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x7 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	x8 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, x5);
	let t0 = ib37383fc6b69d8a0(l, lid0, splat(u32::MAX), x1, x7, x6);
	let t1 = !t0;
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = splat(if x9 < x8 { u32::MAX } else { 0 });
			t3 = t3 & t4;
			if !any(&t3) { break; }
			let mut t5 = Z2;
			let t6: R<2>;
			let t7 = bits(&t3);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, x9);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i810d499c41928af9(l, lid0, t3, x5, x9);
				t6 = splat(t11);
			}
			x10 = t6;
			let t12 = ix_on(t3, x10);
			let t13 = ld_u32(x0 as *const u8, t12, 1);
			let t14 = splat(3u32);
			let t15 = ceq_r(t13, t14);
			let t16 = t3 & t15;
			if any(&t16) {
				let t17: R<4>;
				let t18 = bits(&t16);
				if t18.count_ones() <= 2 {
					let mut t19 = [0u32; 16];
					let mut t20 = t18;
					while t20 != 0 {
						let j = t20.trailing_zeros() as usize;
						t20 &= t20 - 1;
						let t21 = if30327ed8a1369aa(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
						t19[j] = vgetq_lane_u32::<0>(t21[0]);
						t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
					}
					t17 = regs4(t19);
				} else {
					t17 = if30327ed8a1369aa(l, lid0, t16, x0, x1, x2, x7, x6, x9);
				}
				let t22 = splat(4u32);
				let t23 = x10 + t22;
				let t24 = ix_on(t16, t23);
				let t25 = ld_u32(x0 as *const u8, t24, 1);
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t27 = splat(255u32);
				let t28 = t26 & t27;
				let t29: R<4>;
				let t30 = bits(&t16);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = if30327ed8a1369aa(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, t31[j]);
						t32[j] = vgetq_lane_u32::<0>(t34[0]);
						t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
					}
					t29 = regs4(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					let t36 = splat64(x2 as u64);
					let t37 = splat(x7);
					let t38 = splat(x6);
					t29 = i1054e3d944f18884(l, lid0, t16, x0, t35, t36, t37, t38, t28);
				}
				let t39 = ne64(t17, t29);
				let t40 = t16 & t39;
				{
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t40, t41, res);
					live = live & !t40;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t5[r])));
				if any(&t42) {
					t5 = t5 | t42;
				}
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t5[r])));
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x10);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = if t49 { u32::MAX } else { 0 };
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i6fc59f1b4ef46230(l, lid0, t43, t50, x10);
				}
				let t51 = t43 & t44;
				let mut t52: R<2> = t44;
				if any(&t51) {
					let t53: R<4>;
					let t54 = bits(&t51);
					if t54.count_ones() <= 2 {
						let mut t55 = [0u32; 16];
						let mut t56 = t54;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = if30327ed8a1369aa(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
							t55[8 + j] = vgetq_lane_u32::<0>(t57[2]);
						}
						t53 = regs4(t55);
					} else {
						t53 = if30327ed8a1369aa(l, lid0, t51, x0, x1, x2, x7, x6, x9);
					}
					let t58: R<4>;
					let t59 = bits(&t51);
					if t59.count_ones() <= 2 {
						let t60 = words2(x10);
						let mut t61 = [0u32; 16];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t60[j]);
							t61[j] = vgetq_lane_u32::<0>(t63[0]);
							t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
						}
						t58 = regs4(t61);
					} else {
						let t64 = splat64(x1 as usize as u64);
						let t65 = splat64(x2 as u64);
						let t66 = splat(x4);
						t58 = i0c496610dc9415f0(l, lid0, t51, x0, t64, t65, x3, t66, x10);
					}
					let t67 = ne64(t53, t58);
					t52 = bsl_r(t51, t67, t52);
				}
				let t68 = t43 & t52;
				{
					let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t68, t69, res);
					live = live & !t68;
				}
			}
			let t70 = t3 & live;
			let t71 = x9;
			x9 = x9.wrapping_add(1u32);
			t3 = t3 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_of`.
pub(super) unsafe fn ifcad5b58eb78c146(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wv_xemit`.
pub(super) unsafe fn ifcb6576a7d492083(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(live, t2);
		let t4 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t3, 256);
		let t5 = ix_on(live, t2);
		let t6 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t5, 256);
		let t7 = x5 + x6;
		let t8 = ix_on(live, t2);
		let t9 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t8, 256);
		let t10 = ic0feac778f5355a9(l, lid0, live, t9, x1);
		i3256699002eb6545(l, lid0, live, t4, t6, x4, t7, x3, t10, x2);
	}
	let t11 = splat(1u32);
	res = x6 + t11;
	return res;
}

/// `probe_cmp_at`.
#[inline]
pub(super) unsafe fn ifcd82bab9a0e3f35(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(184u64);
	let t1 = iead50c466dcb0957(l, lid0, live, x0, x1);
	res = iadc6f1702af9186f(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `sk_label_grow`.
pub(super) unsafe fn ifcfb4ff9db94eecb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = 2u32.wrapping_mul(((x0.wrapping_add(56usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) <= x1;
	if !t0 {
		t0 = x1 >= 2048u32;
	}
	if t0 {
		return;
	}
	x2 = 0u32;
	loop {
		if !(x2 < x1) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			x4 = (x0.wrapping_add(18768usize).wrapping_add((x2 as u64).wrapping_mul(16u64) as usize).wrapping_add((x3 as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4 as u32);
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4.wrapping_shr(32u64 as u32) as u32);
			let t1 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(2u32.wrapping_mul(x1) as u64);
	x5 = 0u32;
	loop {
		if !(x5 < 2u32.wrapping_mul(x1)) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	x6 = 0u32;
	't4: loop {
		if !(x6 < x1) { break; }
		't5: {
			x7 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			x8 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			if ((x7) == (-1i64)) {
				break 't5;
			}
			x9 = i20db506055162fab(l, lid0, live, x0, x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x8);
			let t6 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
			(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
		}
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `rec_b`.
#[inline]
pub(super) unsafe fn ifd164391b4825da7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `ranged_get`.
pub(super) unsafe fn ifd4caa56b51b686f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = ie0ed307f4b175115(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i858d8ff0e83197a8(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `order_fences_inner`.
pub(super) unsafe fn ifd759c8998fd927b(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
		let t12 = i82acf252ea7e1c6e(l, lid0, live, t0.as_ptr(), arg1, arg2);
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13: R<2>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t14 = (x34 as *const u8).add((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
			t13 = R(core::array::from_fn(|r| vld1q_u32((t14 as *const u32).add(4 * r))));
		} else {
			let mut t15 = Z2;
			if ((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t16 = (x34 as *const u8).add((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
				let t17 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t15 = ldj_u32(|j| t16.add(j * t17) as *const u8);
			} else {
				let t18: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))));
				let t19 = ix_on(live, t18);
				t15 = ld_u32(x34 as *const u8, t19, 1);
			}
			t13 = t15;
		}
		let t20: u32 = (t12.as_ptr().wrapping_add(80usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t21 = splat(t20);
		let t22 = i9979b73d1746b66f(l, lid0, live, t12.as_ptr(), t13, t21);
		let t23: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add((t12.as_ptr().wrapping_add(124usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
		let t24 = words2(t23);
		stj_u64(live, t22, |j| (x34 as *mut u8).add(t24[j] as usize * 1));
	}
}

/// `atoms_set`.
#[inline]
pub(super) unsafe fn ifd980862627f80c9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) {
	let mut live = splat(u32::MAX);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `wv_px_first`.
pub(super) unsafe fn ifdcd743e7e9dcd35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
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
			let t29 = splat(x5);
			let t30 = ceq_r(t24, t29);
			let t31 = t18 & t30;
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = live & !t31;
			}
			let t33 = t18 & live;
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t35 = t0 & live;
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `runs_diff`.
pub(super) unsafe fn ifdeb45ecfaea103e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i3af991f764e4a7cc(l, lid0, live, x0, x1, x2);
}

/// `extra_col`.
pub(super) unsafe fn ife423366230c8253(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 32u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = (x0.wrapping_add((64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64) as usize) as *const u8).read_unaligned() as u32;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `wv_known_mask`.
pub(super) unsafe fn ife986f66a3317ca9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let t3 = words4(x0);
			let t4 = words2(x1);
			let mut t5 = [0u32; 8];
			let mut t6 = t2;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, t4[j]);
				t5[j] = t7;
			}
			t1 = regs2(t5);
		} else {
			t1 = icbe997ebadc373c4(l, lid0, t0, x0, x1);
		}
		let t8 = splat(x3);
		let t9 = clt_r(t8, t1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words2(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x3);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat(x3);
			t10 = ia1359a0fdae0f49b(l, lid0, t0, x1, t16);
		}
		let t17: R<2>;
		let t18 = bits(&t0);
		if t18.count_ones() <= 2 {
			let t19 = words4(x0);
			let t20 = words2(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = regs2(t21);
		} else {
			t17 = i6fc59f1b4ef46230(l, lid0, t0, x0, t10);
		}
		let t24 = t0 & t17;
		{
			let t25 = splat(1u32.wrapping_shl(x3 as u32));
			let t26 = x2 | t25;
			x2 = bsl_r(t24, t26, x2);
		}
		let t27 = t0 & live;
		let t28 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `kill_place`.
pub(super) unsafe fn ifea1c13c539d0861(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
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
				let t5 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, t4, x9);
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

/// `wv_ends_here`.
pub(super) unsafe fn ifeb5f9410ca8fe92(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = i5ad524bd31389b49(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i57573a10148c7564(l, lid0, live, t9, t8);
	res = i9bf1d2051ef4eca5(l, lid0, live, t10);
	return res;
}

/// `px_at`.
#[inline]
pub(super) unsafe fn ifecf60dd9925c101(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 328u32.wrapping_add(4u32.wrapping_mul(x0));
	return res;
}

/// `wv_next`.
pub(super) unsafe fn ifee4d39221679325(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3: R<2>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x2);
			let t7 = words2(x3);
			let mut t8 = [0u32; 8];
			let mut t9 = t4;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i2d899b1a706b6969(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t3 = regs2(t8);
		} else {
			t3 = i61228f1b7dbd0f92(l, lid0, t2, x0, x2, x3);
		}
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t11 = splat(3u32);
		let t12 = ceq_r(x1, t11);
		let t13 = live & t12;
		if any(&t13) {
			let t14 = splat(1u32);
			let t15 = x3 + t14;
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let mut t19 = [0u32; 8];
				let mut t20 = t17;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i920e942b95977ca7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8);
					t19[j] = t21;
				}
				t16 = regs2(t19);
			} else {
				t16 = i8f20f1e01d651a90(l, lid0, t13, x0);
			}
			let t22 = clt_r(t15, t16);
			let mut t23 = Z2;
			let t24 = t13 & t22;
			let t25 = t13 & !t22;
			{
				let t26 = x3 + t14;
				t23 = bsl_r(t24, t26, t23);
			}
			{
				let t27 = splat(4294967295u32);
				t23 = bsl_r(t25, t27, t23);
			}
			res = bsl_r(t13, t23, res);
			live = live & !t13;
		}
		if any(&live) {
			let t28 = splat(4294967295u32);
			res = bsl_r(live, t28, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_port`.
pub(super) unsafe fn iff30fdb0aa4d3936(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = ibcc45655ab04841c(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat(2u32);
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat(0i32 as u32);
	let t6: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t4[r]), vreinterpretq_s32_u32(t5[r]))));
	let t7 = live & t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words2(x3);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i9a17bea5323e9943(l, lid0, splat(u32::MAX), x0, x1, x2, t11[j], x4);
				t12[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t9 = regs2(t12);
		} else {
			t9 = ieb6d55c18f642f8f(l, lid0, t7, x0, x1, x2, x3, x4);
		}
		let t15 = splat(4294967295u32);
		let t16 = ceq_r(t9, t15);
		t8 = bsl_r(t7, t16, t8);
	}
	x7 = t8;
	let mut t17 = Z2;
	let t18 = live & x7;
	let t19 = live & !x7;
	{
		let t20 = splat(2147483648u32);
		t17 = bsl_r(t18, t20, t17);
	}
	{
		let t21 = Z2;
		t17 = bsl_r(t19, t21, t17);
	}
	res = x6 | t17;
	return res;
}

/// `cache_commit_commit_items_inner`.
pub(super) unsafe fn iff3c177097802968(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = i431ce93450f10a33(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i431ce93450f10a33(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `rr_first`.
#[inline]
pub(super) unsafe fn iff5d59de5f66c630(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	res = i58cad439ad859802(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	return res;
}

/// `fx_n`.
pub(super) unsafe fn iff6431d6b59bd218(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = splat(8u32);
	let t4 = t3 * x1;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = splat(4u32);
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	res = lda_u32(t10, live);
	return res;
}

/// `clif_f17_parent`.
pub(super) unsafe fn iffa941b041c79732(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = iad3cc44ffa25869a(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	x5 = lo(t0);
	x6 = lo(x4);
	let t1 = i093945812fe99b45(l, lid0, live, x0, x1, x2, 3u32);
	x7 = t1 + x6;
	x8 = regs2(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7)))));
	let t2 = splat(240u32);
	let t3 = cge_r(x8, t2);
	let t4 = splat(255u32);
	let t5 = cne_r(x8, t4);
	let t6 = t3 & t5;
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		let t10 = splat(239u32);
		let t11 = x8 - t10;
		t7 = bsl_r(t8, t11, t7);
	}
	{
		let t12 = Z2;
		t7 = bsl_r(t9, t12, t7);
	}
	x9 = t7;
	x10 = x3 - x9;
	let t13 = x7 - x9;
	x11 = regs2(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t13)))));
	let t14 = ceq_r(x11, t4);
	let t15 = live & t14;
	{
		let t16: R<2>;
		let t17 = bits(&t15);
		let t18 = words4(x0);
		let t19 = words4(x1);
		let t20 = words4(x2);
		let t21 = words2(x10);
		let mut t22 = [0u32; 8];
		let mut t23 = t17;
		while t23 != 0 {
			let j = t23.trailing_zeros() as usize;
			t23 &= t23 - 1;
			let t24 = ib6c209cf5bbf4463(l, lid0, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, 4u32, t21[j]);
			t22[j] = t24;
		}
		t16 = regs2(t22);
		x11 = bsl_r(t15, t16, x11);
	}
	let t25 = Z2;
	let t26 = ceq_r(x11, t25);
	let t27 = cgt_r(x11, x10);
	let t28 = t26 | t27;
	let mut t29 = Z2;
	let t30 = live & t28;
	let t31 = live & !t28;
	{
		let t32 = splat(4294967295u32);
		t29 = bsl_r(t30, t32, t29);
	}
	{
		let t33 = x10 - x11;
		t29 = bsl_r(t31, t33, t29);
	}
	res = t29;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn iffaacc75258f0236(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i95b8bc0496d49530(l, lid0, live, x0, x1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn iffdbba48affd9100(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

