//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `src_item`.
pub(super) unsafe fn i43f0d1e2bf885e05(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 64]; 8] {
    let a0: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(196usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = ib615182005249911(l, lid0, live, x0, a0);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x4_16 = (t0.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
	x4_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x4_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x4_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x4_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x4_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x4_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x4_48 = (t0.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
	x4_52 = (t0.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
	x4_56 = (t0.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
	x4_60 = (t0.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x6 = x4_36.wrapping_sub(x4_32);
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
		(t3.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
		(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
		(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
		(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
		(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
		let t4: R<2>;
		let t5 = bits(&t1);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5ca4b6ff67040eb(l, lid0, splat(u32::MAX), t3.as_ptr());
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = ia5ca4b6ff67040eb(l, lid0, t1, t3.as_ptr());
			t4 = splat(t9);
		}
		x7 = t4;
		let t10 = splat(x6);
		let t11 = t10 + x7;
		let t12 = clt_r(x1, t11);
		let t13 = splat(if x5.wrapping_add(1u32) == a1 { u32::MAX } else { 0 });
		let t14 = t12 | t13;
		let t15 = t1 & t14;
		if any(&t15) {
			let t16 = splat(x6);
			let t17 = cge_r(x1, t16);
			(*x3) = bsl_r(t15, t17, *x3);
			let mut t18 = Z2;
			let t19 = t15 & (*x3);
			let t20 = t15 & !(*x3);
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), x4_16);
						t23[j] = t25;
					}
					t21 = regs2(t23);
				} else {
					let t26 = i155e2e3d3c310fd2(l, lid0, t19, x4_16);
					t21 = splat(t26);
				}
				let t27 = t21 + x1;
				let t28 = splat(x6);
				let t29 = t27 - t28;
				let t30: R<4>;
				let t31 = bits(&t19);
				if t31.count_ones() <= 2 {
					let t32 = words2(t29);
					let mut t33 = [0u32; 16];
					let mut t34 = t31;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i437f47d9818a894f(l, lid0, splat(u32::MAX), x4_16, t32[j], 1u32);
						let t36: u64 = t35 as u64;
						t33[j] = t36 as u32;
						t33[8 + j] = (t36 >> 32) as u32;
					}
					t30 = regs4(t33);
				} else {
					let t37 = splat64(x4_16 as usize as u64);
					let t38 = splat(1u32);
					t30 = i70f3ea17705bc53e(l, lid0, t19, t37, t29, t38);
				}
				let t39: R<2> = lo(t30);
				t18 = bsl_r(t19, t39, t18);
			}
			{
				let t40 = splat(x4_32);
				let t41 = t40 + x1;
				t18 = bsl_r(t20, t41, t18);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t15, t18, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let mut t42 = [0u8; 64];
			(t42.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t42.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t42.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t42.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t42.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
			(t42.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t42.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t42.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t42.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t42.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t42.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t42.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t42.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t42.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t42.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			let t43 = words2(t15);
			for j in 0..8 { if t43[j] != 0 { res[j] = (t42.as_ptr() as *const [u8; 64]).read_unaligned(); } }
			live = live & !t15;
		}
		let t44 = t1 & live;
		if any(&t44) {
			let t45 = splat(x6);
			let t46 = t45 + x7;
			x1 = x1 - t46;
			let t47 = ib615182005249911(l, lid0, t44, x0, x4_40);
			x4_0 = (t47.as_ptr() as *const u32).read_unaligned();
			x4_4 = (t47.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
			x4_8 = (t47.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
			x4_12 = (t47.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
			x4_16 = (t47.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_24 = (t47.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
			x4_28 = (t47.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
			x4_32 = (t47.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
			x4_36 = (t47.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
			x4_40 = (t47.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			x4_44 = (t47.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
			x4_48 = (t47.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			x4_52 = (t47.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
			x4_56 = (t47.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
			x4_60 = (t47.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		}
		let t48 = t1 & live;
		let t49 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = t1 & live;
	}
	res
}

/// `layer_index_on`.
pub(super) unsafe fn i44bfea0578488668(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(x2 as u64);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64(8i64 as u64);
	let t7 = splat64(((x2 & (!7u32)) as i64) as u64) + t6;
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = t9 + splat64(36u64);
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = t11 & t13;
		if !any(&t11) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: R<2> = lo(x3);
		let t17 = t15 + cat_w(t16, Z2);
		x6 = t17 + splat64(x4.wrapping_mul(120u32) as u64);
		let t18 = addrs_w(x6, t11);
		let t19 = x6 + splat64(0u64);
		let t20: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add(0u64 as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = x6 + splat64(4u64);
		let t25: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add(4u64 as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = Z2;
		let t28 = ceq_r(t26, t27);
		let t29 = t23 & t28;
		let t30 = x6 + splat64(8u64);
		let t31: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add(8u64 as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = t29 & t33;
		let t35 = t11 & t34;
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = live & !t35;
		}
		let t37 = t11 & live;
		let t38 = x4;
		x4 = x4.wrapping_add(1u32);
		t11 = t11 & live;
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = live & !live;
	}
	res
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

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i45693f05a5128d5e(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i460bddd0a74831f9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t0, 64);
	i1138100ff4ca0f4d(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u64(x0b as *const u8, t2, 64);
	res = i70f3ea17705bc53e(l, lid0, live, t3, x1, x2);
	return res;
}

/// `square_map_items_inner`.
pub(super) unsafe fn i462775fa221f58ba(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i7cd0efd97831c503(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i7cd0efd97831c503(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `order_seal_inner`.
pub(super) unsafe fn i463341d1d526b81d(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x33_100: u32 = 0;
	let mut x33_112: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = id68cdd190249e4e9(l, lid0, live, t0.as_ptr(), arg1, arg2);
		x33_100 = (t12.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
		x33_112 = (t12.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x34.wrapping_add(352usize) as *mut u64).write_unaligned(x33_112.wrapping_sub(384u32) as u64);
		ie883873d3317f3e4(l, lid0, live, x34, x33_100);
	}
}

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn i4684fc1680ab9df1(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = idf35dccfa457650a(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = idf35dccfa457650a(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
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

/// `clif_tape_number`.
pub(super) unsafe fn i471cda8025804560(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i5ec284a1ebd865dc(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t11);
		} else {
			t5 = i70639f1bb63d1633(l, lid0, t4, x0, x1, x2, x3);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words4(x1);
			let t18 = words4(x2);
			let t19 = words2(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i8d7d4e3c6545f774(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = regs2(t20);
		} else {
			t14 = i3eaf9d207b7899e4(l, lid0, live, x0, x1, x2, x3);
		}
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `blob_find`.
pub(super) unsafe fn i478511bcce29e119(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = if6160b2db2656004(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i179392622e5fd219(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x1);
			let t9 = splat(x7);
			let t10 = i854bea1c32509023(l, lid0, t6, x0, t8, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = bsl_r(t6, t12, x6);
			let t13 = t6 & live;
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15 = !x6;
		let t16 = t2 & t15;
		if any(&t16) {
			t5 = t5 | t16;
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t17) {
			let t18 = splat(x1);
			let t19 = splat(4u32);
			let t20 = i854bea1c32509023(l, lid0, t17, x0, t18, x5, t19);
			let t21: R<2> = lo(t20);
			(*x3)[0] = bsl_r(t17, t21, (*x3)[0]);
			let t22 = splat(x1);
			let t23 = splat(5u32);
			let t24 = i854bea1c32509023(l, lid0, t17, x0, t22, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[1] = bsl_r(t17, t25, (*x3)[1]);
			let t26 = splat(x1);
			let t27 = splat(6u32);
			let t28 = i854bea1c32509023(l, lid0, t17, x0, t26, x5, t27);
			let t29: R<2> = lo(t28);
			(*x3)[2] = bsl_r(t17, t29, (*x3)[2]);
			let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t17, t30, res);
			live = live & !t17;
		}
		let t31 = t2 & live;
		let t32 = i179392622e5fd219(l, lid0, t31, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t31, t32, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t33, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i487a613be041c5cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i58194cdf5b930c13(l, lid0, live, x0, x1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i48e67b186993ebd1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `delta_wide_grid`.
pub(super) unsafe fn i490d8598aff55b18(l: &Launch, lid0: u32, meter: *mut u32, ph: &PhaseP) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = ic4d43222b7c9bb3e(l, lid0, meter, ph);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < ph.w) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add(((meter as *const u8).wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul(ph.k)) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add(ph.w) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i49c70e310a844c8d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `runs_diff`.
#[inline]
pub(super) unsafe fn i4a0bf9b1f8d6fa07(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x2);
}

/// `merge_sort_items_n`.
pub(super) unsafe fn i4a181ee93bc503d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4f1a74bb36d43f37(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i5d2264b9df61bf6a(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `consolidate_passes_inner`.
pub(super) unsafe fn i4a5e1423808c7793(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let [mut x34_16, mut x34_20] = [Z2; 2];
	let mut x34_0 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = i658f586833300721(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ic74384126a25a14c(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x34_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t22, 208);
		iac0ec4c234534908(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x34_0, 12u32, x34_0, x34_16, x34_20, t23, x32);
	}
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn i4a629f1ccbecb1aa(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
	let t16 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ic7754c3dda15e501(l, lid0, t0.as_ptr(), arg2, 1i32 != 0, t16, t17, t18, x30, x31, shared, shared_x28);
}

/// `layer_get`.
#[inline]
pub(super) unsafe fn i4a9258b2847c1a61(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	i15decf39bf45a7f9(l, lid0, live, a0, 1u32);
	let t0 = splat64(a1 as usize as u64);
	res = i70f3ea17705bc53e(l, lid0, live, t0, x1, x2);
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i4ab08e66d6f275c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i529b6981f76f2f69(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i43f0d1e2bf885e05(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let mut t3 = Z2;
	let t4 = live & x3;
	let t5 = live & !x3;
	{
		let t6 = splat((-1i32) as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(1i32 as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4aeee474343c4bce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = id5f3bfe3600ac355(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = t0 & t1;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x6;
		let t6 = splat(x5);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x7, t9);
		let t11 = t2 & t10;
		{
			let t12 = splat(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t2 & live;
		if any(&t13) {
			let t14: R<2>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = words2(x7);
				let t17 = words2(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib7152969f18dc84c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = regs2(t18);
			} else {
				t14 = i3a66735e65fecdee(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21 = t13 & t14;
			{
				res = bsl_r(t21, x7, res);
				live = live & !t21;
			}
		}
		let t22 = t2 & live;
		let t23 = splat(1u32);
		let t24 = x6 + t23;
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = t24 & t25;
		t2 = t2 & live;
	}
	res
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i4b53f68289ef5c42(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<2>, x2: u32, x3: u32, shared: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z2; 10];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = iec1da483fafafada(l, lid0, splat(u32::MAX), x1, x2, shared);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x1);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words2(x1);
				let mut x1_j: u32 = t6[j];
				let t7 = words2(x5);
				let mut x5_j: u32 = t7[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t8 = words2(x5);
				t8[j] = x5_j as u32;
				x5 = regs2(t8);
			}
			break;
		}
		let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32((1u32 & 31) as i32))));
		x5 = bsl_r(t2, t9, x5);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12 = cle_r(t11, x5);
		t10 = t10 & t12;
		if !any(&t10) { break; }
		let mut t13 = Z2;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = bsl_r(t10, t15, x8);
			let mut t16 = t10;
			loop {
				let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				let t18 = clt_r(x8, t17);
				t16 = t16 & t18;
				if !any(&t16) { break; }
				let mut t19 = Z2;
				let t20 = splat(x7);
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t23x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(4 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0)), vld1q_u32(t23x.as_ptr().add(4))]);
				let t24: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26 = x9 * t25;
					t24 = t26 + x10;
				} else {
					let t27 = splat(2u32);
					let t28 = x9 * t27;
					let t29 = splat(x7);
					let t30 = t28 * t29;
					t24 = t30 + x10;
				}
				x11 = t24;
				let t31: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33 = x9 * t32;
					let t34 = splat(x6);
					let t35 = t33 + t34;
					let t36 = t35 - t1;
					t31 = t36 - x10;
				} else {
					let t37 = splat(x7);
					t31 = x11 + t37;
				}
				x12 = t31;
				let t38 = cge_r(x12, x1);
				let t39 = t16 & t38;
				if any(&t39) {
					t19 = t19 | t39;
				}
				let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t19[r])));
				if any(&t40) {
					let t41 = splat(8u32);
					let t42 = t41 * x11;
					let t43 = splat(336u32);
					let t44 = t43 + t42;
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46 = t41 * x12;
					let t47 = t43 + t46;
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50 = t40 & t49;
					{
						let t51 = t41 * x11;
						let t52 = t43 + t51;
						let t53 = words2(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54 = t41 * x12;
						let t55 = t43 + t54;
						let t56 = words2(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57 = t16 & live;
				let t58 = splat(x3);
				let t59 = x8 + t58;
				x8 = bsl_r(t57, t59, x8);
			}
			i33c4e8cd5e2c45f5(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60 = t10 & live;
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z2;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64 = clt_r(t63, x1);
		t62 = t62 & t64;
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66 = clt_r(t65, x1);
		let mut t67 = Z4;
		let t68 = t62 & t66;
		let t69 = t62 & !t66;
		if any(&t68) {
			let t70: R<4>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				let t73 = vld2q_u32((t71 as *const u32).add(8));
				t70 = R([t72.0, t73.0, t72.1, t73.1]);
			} else {
				let mut t74 = Z4;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t75 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t76 = (8u32 as usize) * 1;
					t74 = ldj_u64(|j| t75.add(j * t76) as *const u8);
				} else {
					let t77: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t78 = ix_on(t68, t77);
					t74 = ld_u64(x0 as *const u8, t78, 1);
				}
				t70 = t74;
			}
			t67 = bsl_w(t68, t70, t67);
		}
		{
			let t79 = splat64(0i64 as u64);
			t67 = bsl_w(t69, t79, t67);
		}
		x18 = t67;
		let t80 = clt_r(t65, x1);
		let t81: R<4>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t82 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t83 = vld2q_u32((t82 as *const u32).add(0));
			let t84 = vld2q_u32((t82 as *const u32).add(8));
			t81 = R([t83.0, t84.0, t83.1, t84.1]);
		} else {
			let mut t85 = Z4;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t86 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t87 = (8u32 as usize) * 1;
				t85 = ldj_u64(|j| t86.add(j * t87) as *const u8);
			} else {
				let t88: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t89 = ix_on(t62, t88);
				t85 = ld_u64(x0 as *const u8, t89, 1);
			}
			t81 = t85;
		}
		let t90 = ne64(t81, x18);
		let t91 = ceq_r(t65, t61);
		let t92 = t91 | t90;
		x19 = t80 & t92;
		let mut t93 = Z2;
		let t94 = t62 & x19;
		let t95 = t62 & !x19;
		{
			t93 = bsl_r(t94, t1, t93);
		}
		{
			t93 = bsl_r(t95, t61, t93);
		}
		let t96 = idb5e05d71bba5f16(l, lid0, t62, t93, x2, x3, shared);
		let t97 = iota(0u32);
		let t98 = ix_on(t62, t97);
		x20_0 = ld_u32((t96.as_ptr() as *const u8) as *const u8, t98, 8);
		let t99 = ix_on(t62, t97);
		x20_4 = ld_u32((t96.as_ptr() as *const u8).wrapping_add(4) as *const u8, t99, 8);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t100 = t62 & x19;
		{
			let t101 = x15 + x20_0;
			let t102 = splat(8u32);
			let t103 = t102 * t101;
			let t104 = splat(336u32);
			let t105 = t104 + t103;
			let t106 = words2(t105);
			stj_u64(t100, x18, |j| (x0 as *mut u8).add(t106[j] as usize * 1));
		}
		let t107 = x15 + x20_4;
		x15 = bsl_r(t62, t107, x15);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t108 = t62 & live;
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t109 = iota(x2);
		let t110 = ceq_r(t109, t61);
		let t111 = live & t110;
		{
			let t112 = splat(8u32);
			let t113 = t112 * x15;
			let t114 = splat(16u32);
			let t115 = t114 + t113;
			let t116 = words2(t115);
			let t117 = bits(&t111);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
			let t118 = words2(x15);
			let t119 = bits(&t111);
			if t119 != 0 { let j = 31 - t119.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t118[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i4b7522251c5bba93(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = ia3ea3b873bcc775e(l, lid0, live, x0, &mut (*x1), x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = ie14263f264ff1a77(l, lid0, live, x0, &mut (*x1), x2, t1, t3, 1u32);
	x4 = lo(t4);
	x5 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 76u32);
	let t5 = clt_r(x4, x5);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x4, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ia2dbc661e811cffd(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
		x6 = lo(t7);
		let t8 = x4 - x5;
		let t9 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 80u32);
		let t10 = t8 * t9;
		let t11 = x5 + t10;
		let t12 = t11 + x6;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `text_len`.
pub(super) unsafe fn i4bd26c19830075e7(l: &Launch, lid0: u32, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = ia0861403ac409a4e(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4cdfbbebd37ec974(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = i8b0e142c3b13ecea(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = ib7152969f18dc84c(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `kept_of`.
pub(super) unsafe fn i4cf6d34b1e4ab997(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: *const u8, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = if6160b2db2656004(l, lid0, live, x0, a0, x2, x4);
	x12 = Z2;
	x13 = i179392622e5fd219(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x13, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let mut t4 = Z2;
		let t5 = i1a1932d2012f1ffa(l, lid0, t1, x0, x1, x13);
		let t6 = !t5;
		let t7 = t1 & t6;
		if any(&t7) {
			t4 = t4 | t7;
		}
		let t8: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t4[r])));
		if any(&t8) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t9 = x7 + x12;
					let t10 = splat(a0);
					let t11 = splat(x14);
					let t12 = i7fbe385e68b0fc87(l, lid0, t8, x0, t10, x13, t11);
					let t13 = bits(&t8);
					if t13.count_ones() <= 2 {
						let t14 = words2(t9);
						let t15 = words4(t12);
						let mut t16 = t13;
						while t16 != 0 {
							let j = t16.trailing_zeros() as usize;
							t16 &= t16 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t14[j], x14, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64);
						}
					} else {
						let t17 = splat64(x6 as usize as u64);
						i38db9bbbc7b2a317(l, lid0, t8, t17, t9, x14, t12);
					}
					let t18 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t19 = x7 + x12;
				let t20 = bits(&t8);
				if t20.count_ones() <= 2 {
					let t21 = words2(t19);
					let t22 = words2(x5);
					let mut t23 = t20;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						i4a0bf9b1f8d6fa07(l, lid0, splat(u32::MAX), x6, t21[j], t22[j] as i32);
					}
				} else {
					let t24 = splat64(x6 as usize as u64);
					ieb155301f9059575(l, lid0, t8, t24, t19, x5);
				}
			}
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[r])));
			let t28 = t27 & t8;
			if any(&t28) {
				let t29 = x9 + x12;
				let t30 = bits(&t8);
				if t30.count_ones() <= 2 {
					let t31 = words2(t29);
					let t32 = words4(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i48e67b186993ebd1(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					i4ffaa5eee5fc2c74(l, lid0, t8, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = x12 - t8;
		}
		let t35 = t1 & live;
		let t36 = i179392622e5fd219(l, lid0, t35, t0.as_ptr() as *const u8, 0u32);
		x13 = bsl_r(t35, t36, x13);
	}
	res = x12;
	return res;
}

/// `part_at`.
pub(super) unsafe fn i4e95350f6e635b18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = x1 + t14;
	let t16 = t5 * t15;
	let t17 = t13 + t16;
	let t18: R<2> = lo(t17);
	let t19 = t11 + cat_w(t18, Z2);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = t5 * x2_0;
	let t25 = t23 + t24;
	let t26: R<2> = lo(t25);
	let t27 = t21 + cat_w(t26, Z2);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = t5 * x2_4;
	let t33 = t31 + t32;
	let t34: R<2> = lo(t33);
	let t35 = t29 + cat_w(t34, Z2);
	let t36 = lda_u32(t35, live);
	x2_12 = t36 - x2_8;
	let t37 = x2_4 - x2_0;
	x2_16 = t37 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t38 = [[0u8; 24]; 8];
	let t39 = words2(x2_0);
	let t40 = words2(x2_4);
	let t41 = words2(x2_8);
	let t42 = words2(x2_12);
	let t43 = words2(x2_16);
	let t44 = words2(x2_20);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `src_item`.
pub(super) unsafe fn i4e96a943050ea542(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 64]; 8] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z2; 16];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 208);
	let t3 = iff09ef568857805a(l, lid0, live, x0b, x0i, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 64);
	let t6 = ix_on(live, t4);
	x4_4 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t6, 64);
	let t7 = ix_on(live, t4);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t7, 64);
	let t8 = ix_on(live, t4);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t8, 64);
	let t9 = ix_on(live, t4);
	x4_16 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t9, 64);
	let t10 = addrs_w(x4_16, live);
	let t11 = ix_on(live, t4);
	x4_24 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(24) as *const u8, t11, 64);
	let t12 = ix_on(live, t4);
	x4_28 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(28) as *const u8, t12, 64);
	let t13 = ix_on(live, t4);
	x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t13, 64);
	let t14 = ix_on(live, t4);
	x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t14, 64);
	let t15 = ix_on(live, t4);
	x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t15, 64);
	let t16 = ix_on(live, t4);
	x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t16, 64);
	let t17 = ix_on(live, t4);
	x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t17, 64);
	let t18 = ix_on(live, t4);
	x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t18, 64);
	let t19 = ix_on(live, t4);
	x4_56 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56) as *const u8, t19, 64);
	let t20 = ix_on(live, t4);
	x4_60 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(60) as *const u8, t20, 64);
	x5 = 0u32;
	let mut t21 = live;
	loop {
		let t22 = splat(if true { u32::MAX } else { 0 });
		t21 = t21 & t22;
		if !any(&t21) { break; }
		x6 = x4_36 - x4_32;
		let mut t23 = [[0u8; 64]; 8];
		let t24 = words2(x4_0);
		let t25 = words2(x4_4);
		let t26 = words2(x4_8);
		let t27 = words2(x4_12);
		let t28 = words4(x4_16);
		let t29 = words2(x4_24);
		let t30 = words2(x4_28);
		let t31 = words2(x4_32);
		let t32 = words2(x4_36);
		let t33 = words2(x4_40);
		let t34 = words2(x4_44);
		let t35 = words2(x4_48);
		let t36 = words2(x4_52);
		let t37 = words2(x4_56);
		let t38 = words2(x4_60);
		for j in 0..8 { (t23[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t23[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t29[j]); (t23[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t30[j]); (t23[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t31[j]); (t23[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t32[j]); (t23[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t33[j]); (t23[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t34[j]); (t23[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t35[j]); (t23[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t36[j]); (t23[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t37[j]); (t23[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t38[j]); }
		let t39: R<2>;
		let t40 = bits(&t21);
		if t40.count_ones() <= 2 {
			let mut t41 = [0u32; 8];
			let mut t42 = t40;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = ((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t44 = ia5ca4b6ff67040eb(l, lid0, splat(u32::MAX), t43);
				t41[j] = t44;
			}
			t39 = regs2(t41);
		} else {
			t39 = i7bd67abe883134ff(l, lid0, t21, t23.as_ptr() as *const u8, 0u32);
		}
		x7 = t39;
		let t45 = x6 + x7;
		let t46 = clt_r(x1, t45);
		let t47 = ix_on(t21, t0);
		let t48 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t47, 208);
		let t49 = splat(x5.wrapping_add(1u32));
		let t50 = ceq_r(t49, t48);
		let t51 = t46 | t50;
		let t52 = t21 & t51;
		if any(&t52) {
			let t53 = cge_r(x1, x6);
			(*x3) = bsl_r(t52, t53, *x3);
			let mut t54 = Z2;
			let t55 = t52 & (*x3);
			let t56 = t52 & !(*x3);
			if any(&t55) {
				let t57: R<2>;
				let t58 = bits(&t55);
				if t58.count_ones() <= 2 {
					let t59 = words4(x4_16);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
						t60[j] = t62;
					}
					t57 = regs2(t60);
				} else {
					t57 = ied1a1717c6a5b3c8(l, lid0, t55, x4_16);
				}
				let t63 = t57 + x1;
				let t64 = t63 - x6;
				let t65: R<4>;
				let t66 = bits(&t55);
				if t66.count_ones() <= 2 {
					let t67 = words4(x4_16);
					let t68 = words2(t64);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j], 1u32);
						let t72: u64 = t71 as u64;
						t69[j] = t72 as u32;
						t69[8 + j] = (t72 >> 32) as u32;
					}
					t65 = regs4(t69);
				} else {
					let t73 = splat(1u32);
					t65 = i70f3ea17705bc53e(l, lid0, t55, x4_16, t64, t73);
				}
				let t74: R<2> = lo(t65);
				t54 = bsl_r(t55, t74, t54);
			}
			{
				let t75 = x4_32 + x1;
				t54 = bsl_r(t56, t75, t54);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t52, t54, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let mut t76 = [[0u8; 64]; 8];
			let t77 = words2(x4_0);
			let t78 = words2(x4_4);
			let t79 = words2(x4_8);
			let t80 = words2(x4_12);
			let t81 = words4(x4_16);
			let t82 = words2(x4_24);
			let t83 = words2(x4_28);
			let t84 = words2(x4_32);
			let t85 = words2(x4_36);
			let t86 = words2(x4_40);
			let t87 = words2(x4_44);
			let t88 = words2(x4_48);
			let t89 = words2(x4_52);
			let t90 = words2(x4_56);
			let t91 = words2(x4_60);
			for j in 0..8 { (t76[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t77[j]); (t76[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t78[j]); (t76[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t79[j]); (t76[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t80[j]); (t76[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t81[8 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8); (t76[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t82[j]); (t76[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t83[j]); (t76[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t84[j]); (t76[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t85[j]); (t76[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t86[j]); (t76[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t87[j]); (t76[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t88[j]); (t76[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t89[j]); (t76[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t90[j]); (t76[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t91[j]); }
			let t92 = words2(t52);
			for j in 0..8 { if t92[j] != 0 { res[j] = (((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = live & !t52;
		}
		let t93 = t21 & live;
		if any(&t93) {
			let t94 = x6 + x7;
			x1 = x1 - t94;
			let t95 = iff09ef568857805a(l, lid0, t93, x0b, x0i, x4_40);
			let t96 = ix_on(t93, t4);
			x4_0 = ld_u32((t95.as_ptr() as *const u8) as *const u8, t96, 64);
			let t97 = ix_on(t93, t4);
			x4_4 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(4) as *const u8, t97, 64);
			let t98 = ix_on(t93, t4);
			x4_8 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(8) as *const u8, t98, 64);
			let t99 = ix_on(t93, t4);
			x4_12 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(12) as *const u8, t99, 64);
			let t100 = ix_on(t93, t4);
			x4_16 = ld_u64((t95.as_ptr() as *const u8).wrapping_add(16) as *const u8, t100, 64);
			let t101 = addrs_w(x4_16, t93);
			let t102 = ix_on(t93, t4);
			x4_24 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(24) as *const u8, t102, 64);
			let t103 = ix_on(t93, t4);
			x4_28 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(28) as *const u8, t103, 64);
			let t104 = ix_on(t93, t4);
			x4_32 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(32) as *const u8, t104, 64);
			let t105 = ix_on(t93, t4);
			x4_36 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(36) as *const u8, t105, 64);
			let t106 = ix_on(t93, t4);
			x4_40 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(40) as *const u8, t106, 64);
			let t107 = ix_on(t93, t4);
			x4_44 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(44) as *const u8, t107, 64);
			let t108 = ix_on(t93, t4);
			x4_48 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(48) as *const u8, t108, 64);
			let t109 = ix_on(t93, t4);
			x4_52 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(52) as *const u8, t109, 64);
			let t110 = ix_on(t93, t4);
			x4_56 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(56) as *const u8, t110, 64);
			let t111 = ix_on(t93, t4);
			x4_60 = ld_u32((t95.as_ptr() as *const u8).wrapping_add(60) as *const u8, t111, 64);
		}
		let t112 = t21 & live;
		let t113 = x5;
		x5 = x5.wrapping_add(1u32);
		t21 = t21 & live;
	}
	res
}

/// `delta_batch_out_inner`.
pub(super) unsafe fn i4ebd4cf6bb5a21a9(l: &Launch, lid0: u32, bp: &BatchP, meter: *mut u32, batch: *mut u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = bp.w;
    let a1: u32 = bp.ns;
    let a2: u32 = bp.map_at;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = (meter as *const u8).wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<2>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 8];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = regs2(t6);
				let t9 = t4 & live;
				if any(&t9) {
					((batch as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a1) { break; }
					x7 = ((batch as *const u8).wrapping_add((a2.wrapping_add(x4.wrapping_mul(a1)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						((batch as *const u8).wrapping_add((65u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t10 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t11 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `src_of`.
pub(super) unsafe fn i4f1a74bb36d43f37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 208] {
	let mut x4 = [0u8; 208];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x4.as_mut_ptr() as *const u8) as *mut u8, 176); }
	if x3 {
		let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(t0);
		((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned().wrapping_add(344usize));
		((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned((x2 as *const u32).read_unaligned());
		let t1: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned();
		let t2 = ib982d6185cf64269(l, lid0, live, t1);
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(t2);
		((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(4294967295u32);
		((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(0u32);
		res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(x5_4);
	((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned(x5_8);
	let t3 = if229e26828adcf7e(l, lid0, live, x0, x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(t3.wrapping_add(424usize));
	((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(0u32);
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t4 = ib615182005249911(l, lid0, live, x0, x6);
		let t5 = ia5ca4b6ff67040eb(l, lid0, live, t4.as_ptr());
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *const u32).read_unaligned().wrapping_add((t4.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t4.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t5)));
		x6 = (t4.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i4ffaa5eee5fc2c74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4 = words2(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i5136a0d67183a2f0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn i5158109519dc2e41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn i515eb7168cb5f037(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i519f1e8d01e9d809(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x3) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i51b3d2da67a52daa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8b9fbeadca8e991c(l, lid0, live, x0, x1, x2, x3);
	res = i002d535e3d8f70ad(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn i527ee514261f6b3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i519f1e8d01e9d809(l, lid0, live, x0, &mut (*x1), x2, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x5 = ia3ea3b873bcc775e(l, lid0, live, x0, &mut (*x1), x2, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = ie14263f264ff1a77(l, lid0, live, x0, &mut (*x1), x2, x5, t3, 8u32);
	let t5 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x4)))));
	res = t4 & t5;
	return res;
}

/// `runs_sign`.
#[inline]
pub(super) unsafe fn i529b6981f76f2f69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `clif_tape_end`.
pub(super) unsafe fn i530db00bece45f47(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i084efc21c06bd909(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t11);
		} else {
			t5 = ic38c77929f25f67b(l, lid0, t4, x0, x1, x2, x3);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words4(x1);
			let t18 = words4(x2);
			let t19 = words2(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i8e5d643f06f87996(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = regs2(t20);
		} else {
			t14 = i28ad3e43f09c9b57(l, lid0, live, x0, x1, x2, x3);
		}
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `clif_f17_group`.
pub(super) unsafe fn i53428a3efec80be4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = (44u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1: R<2> = lo(x3);
	let t2: R<2> = lo(*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>));
	let t3 = cat_w(t1, Z2) * cat_w(t2, Z2);
	let t4 = shr64(t3, 35u64 as u32);
	x4 = lo(t4);
	let t5 = (20u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t6 = splat(64u32);
	let t7 = x4 * t6;
	x5 = (*((*x1)[t5 / 8].as_mut_ptr().add((t5 % 8 / 4) * 2) as *mut R<2>)) + t7;
	let t8: R<2> = lo(x5);
	let t9 = shl64(cat_w(t8, Z2), 32u64 as u32);
	let t10 = (40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t11 = x4 * (*((*x1)[t10 / 8].as_mut_ptr().add((t10 % 8 / 4) * 2) as *mut R<2>));
	let t12 = x3 - t11;
	let t13: R<2> = lo(t12);
	res = t9 | cat_w(t13, Z2);
	return res;
}

/// `side_a`.
pub(super) unsafe fn i53473e6930dfeb65(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `sw_of`.
pub(super) unsafe fn i53667d1c4fe1f209(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> [u8; 40] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut x3_32: u32 = 0;
	let mut x3_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = id485d043f084d5f2(l, lid0, live, 320u32);
	x4 = t0.wrapping_add(4194304u32);
	x5 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3_8 = x4;
	x4 = id485d043f084d5f2(l, lid0, live, x4.wrapping_add(8u32.wrapping_mul(x1)));
	x3_12 = x4;
	x4 = id485d043f084d5f2(l, lid0, live, x4.wrapping_add(8u32.wrapping_mul(x5.wrapping_add(1u32))));
	x3_16 = x4;
	let t1 = i407b4bff98b9e255(l, lid0, live, x1);
	x4 = id485d043f084d5f2(l, lid0, live, x4.wrapping_add(16u32.wrapping_mul(t1)));
	x3_20 = x4;
	x4 = id485d043f084d5f2(l, lid0, live, x4.wrapping_add(8u32.wrapping_mul(x2)));
	x3_24 = x4;
	x4 = id485d043f084d5f2(l, lid0, live, x4.wrapping_add(4u32.wrapping_mul(x2)));
	x3_28 = x4;
	x4 = id485d043f084d5f2(l, lid0, live, x4.wrapping_add(4u32.wrapping_mul(x2)));
	x3_32 = x4;
	let mut t2 = [0u8; 40];
	(t2.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	(t2.as_mut_ptr().add(32) as *mut u32).write_unaligned(x3_32);
	(t2.as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36);
	res = (t2.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `clif_f17_size`.
pub(super) unsafe fn i536c2dd047396ae5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = iad3cc44ffa25869a(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	let t1: R<2> = lo(t0);
	let t2: R<2> = lo(x4);
	let t3 = ic541a76e5282e165(l, lid0, live, x0, x1, x2, t1, t2, 0u32, 1u32, x3);
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i53751878b89cfad6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x4, mut x6, mut x7, mut x13] = [Z2; 4];
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x4 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x5 = i039bcef41d85ac2c(l, lid0, live, x0, x1, x2, x4);
	let t0 = splat(8u32);
	x6 = x4 * t0;
	x7 = x3 - x6;
	let t1 = Z2;
	let t2 = ceq_r(x7, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x5);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let mut t10 = [0u32; 8];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i3d6f3930dbcfe757(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, 1u32);
				t10[j] = t12;
			}
			t5 = regs2(t10);
		} else {
			t5 = i864320281444e15c(l, lid0, live, x0, x1, x2, 1u32);
		}
		let t13 = splat(1u32);
		let t14 = ceq_r(t5, t13);
		let t15 = live & t14;
		if any(&t15) {
			let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t17: R<2>;
			let t18 = bits(&t15);
			if t18.count_ones() <= 2 {
				let t19 = words4(x0);
				let t20 = words4(x1);
				let t21 = words4(x2);
				let t22 = words2(t16);
				let mut t23 = [0u32; 8];
				let mut t24 = t18;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i604081d78ad3b734(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, 2u32, t22[j]);
					t23[j] = t25;
				}
				t17 = regs2(t23);
			} else {
				t17 = ie8980e446555c93a(l, lid0, t15, x0, x1, x2, 2u32, t16);
			}
			let t26 = splat(1023u32);
			let t27 = x6 & t26;
			x8 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t15)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t17)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
			let t28 = splat(7u32);
			let t29 = t28 - x7;
			let t30 = t29 * t0;
			let t31: R<2> = lo(t30);
			let t32 = shrv64(splat64(!0u64), t31);
			x9 = t32 & splat64(!255u64);
			x8 = x8 & x9;
			x10 = R(core::array::from_fn(|r| vmvnq_u32(x8[r])));
			let t33 = x10 & splat64(9187201950435737471u64);
			let t34 = t33 + splat64(9187201950435737471u64);
			let t35 = t34 | x10;
			let t36 = !t35;
			x11 = t36 & splat64(9259542123273814144u64);
			let t37 = x11 & x9;
			let t38 = eq64(t37, splat64(0u64));
			let t39 = t15 & t38;
			if any(&t39) {
				let t40 = x8 & splat64(71777214294589695u64);
				let t41 = shr64(x8, 8u64 as u32);
				let t42 = t41 & splat64(71777214294589695u64);
				let t43 = t40 + t42;
				x8 = bsl_w(t39, t43, x8);
				let t44 = x8 & splat64(281470681808895u64);
				let t45 = shr64(x8, 16u64 as u32);
				let t46 = t45 & splat64(281470681808895u64);
				let t47 = t44 + t46;
				x8 = bsl_w(t39, t47, x8);
				let t48 = splat(4294967295u32);
				let t49 = lo(x8) & t48;
				let t50 = shr64(x8, 32u64 as u32);
				let t51 = cat_w(t49, Z2) + t50;
				x8 = bsl_w(t39, t51, x8);
				let t52 = x5 + x8;
				let t53: R<2> = lo(t52);
				res = bsl_r(t39, t53, res);
				live = live & !t39;
			}
		}
		if any(&live) {
			x12 = x5;
			x13 = x6 + t13;
			let mut t54 = live;
			loop {
				let t55 = cle_r(x13, x3);
				t54 = t54 & t55;
				if !any(&t54) { break; }
				let t56: R<4>;
				let t57 = bits(&t54);
				if t57.count_ones() <= 2 {
					let t58 = words4(x0);
					let t59 = words4(x1);
					let t60 = words4(x2);
					let t61 = words2(x13);
					let mut t62 = [0u32; 16];
					let mut t63 = t57;
					while t63 != 0 {
						let j = t63.trailing_zeros() as usize;
						t63 &= t63 - 1;
						let t64 = i3f505f35f6f2e1c1(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, 1u32, t61[j]);
						let t65: u64 = t64;
						t62[j] = t65 as u32;
						t62[8 + j] = (t65 >> 32) as u32;
					}
					t56 = regs4(t62);
				} else {
					t56 = i2762079058c7e075(l, lid0, t54, x0, x1, x2, 1u32, x13);
				}
				let t66 = x12 + t56;
				x12 = bsl_w(t54, t66, x12);
				let t67 = t54 & live;
				let t68 = x13 + t13;
				let t69 = x13;
				x13 = t68;
			}
			let t70: R<2> = lo(x12);
			res = bsl_r(live, t70, res);
			live = live & !live;
		}
	}
	res
}

/// `drop_parts_drop_items_inner`.
pub(super) unsafe fn i53bd00662dd15438(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i49c70e310a844c8d(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i49c70e310a844c8d(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `atom_is`.
pub(super) unsafe fn i53bfdeb20d1674fd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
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
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = ie62acdb38c0bffa5(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `n_add`.
#[inline]
pub(super) unsafe fn i5530df9743aa1ba0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn i554b84cc41913876(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = x3.checked_div(a0).unwrap_or(0);
	let t0 = id89867702cc00b69(l, lid0, splat(u32::MAX), x0, x2, x4);
	let t1: u64;
	if t0 {
		t1 = 0u64;
	} else {
		let t2: u32 = (x2.wrapping_add(4usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		t1 = i95003f45e23ba762(l, lid0, x0, a1, x3.checked_rem(a0).unwrap_or(0), x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(32u64) as usize), t2);
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(20usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned(t1);
}

/// `order_open_inner`.
pub(super) unsafe fn i555a5f2f8832b9a2(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x33 = [0u8; 128];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = id68cdd190249e4e9(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t12.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 128); }
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ie2d6c786589e560b(l, lid0, live, x34);
		let t14: u64 = ((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x33.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned())).wrapping_add(t13) as u64;
		let t15 = i6da19d5d55f35905(l, lid0, live, arg5, 1u32, t14);
		if !(t15) {
			return;
		}
		if26a2df008cf06ca(l, lid0, live, x34);
		let t16 = id68cdd190249e4e9(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t16.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 128); }
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		x35 = 0u32;
		loop {
			if !(x35 < 4u32) { break; }
			(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x35) as u64) as usize) as *mut u16).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(64usize).wrapping_add((x35 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t17 = x35;
			x35 = x35.wrapping_add(1u32);
		}
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		i3493ef7f7b80f384(l, lid0, live, x34, ((x33.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
	}
}

/// `rel_seal`.
pub(super) unsafe fn i5593c94f1575f9de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iab27b13fd62717fc(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `sk_decode_in`.
pub(super) unsafe fn i55f16e01f41412d8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				i778dd23b3dfd986a(l, lid0, x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					idaa6d6360ff2d456(l, lid0, x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i7dbe1676cdd622c1(l, lid0, x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn i55f9ebaafbad9858(l: &Launch, lid0: u32, k: R<2>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 1u32;
	loop {
		if !(x2 < 8u32) { break; }
		x3 = if6a0d53e184e9146(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = live & t1;
		{
			let t3 = x0 + x3;
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `cand_id`.
pub(super) unsafe fn i562d019b8c2138ed(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, mut x2: u32) -> u32 {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_40: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	if a0 {
		res = x2;
		return res;
	}
	if ((x2) < ((a1).wrapping_sub(a2))) {
		res = a2.wrapping_add(x2);
		return res;
	}
	x2 = x2.wrapping_sub(a1.wrapping_sub(a2));
	x3 = a3;
	't0: loop {
		let mut t1: bool = x3 != a4;
		if t1 {
			t1 = x3 != 4294967295u32;
		}
		if !t1 { break; }
		let t2 = ib615182005249911(l, lid0, splat(u32::MAX), x0, x3);
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x5 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), x4_16);
		let t3 = i3dc9be76120e6eac(l, lid0, splat(u32::MAX), x4_16);
		x6 = t3.wrapping_sub(x5);
		if ((x2) < (x6)) {
			let t4 = i437f47d9818a894f(l, lid0, splat(u32::MAX), x4_16, x5.wrapping_add(x2), 1u32);
			x7 = t4 as u32;
			let t5: u32;
			if ((x7) < (a2)) {
				t5 = x7;
			} else {
				t5 = 4294967295u32;
			}
			res = t5;
			return res;
		}
		x2 = x2.wrapping_sub(x6);
		x3 = x4_40;
	}
	res = 4294967295u32;
	return res;
}

/// `layer_part`.
pub(super) unsafe fn i56466bfb43af4237(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i155e2e3d3c310fd2(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i3dc9be76120e6eac(l, lid0, live, a0);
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
				let t10 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				let t11: u64 = t10 as u64;
				t8[j] = t11 as u32;
				t8[8 + j] = (t11 >> 32) as u32;
			}
			t5 = regs4(t8);
		} else {
			let t12 = splat64(a0 as usize as u64);
			let t13 = Z2;
			t5 = i70f3ea17705bc53e(l, lid0, t2, t12, x5, t13);
		}
		let t14 = lt64s(t5, x1);
		let t15 = t2 & t14;
		{
			let t16 = splat(1u32);
			let t17 = x5 + t16;
			x2 = bsl_r(t15, t17, x2);
		}
		let t18 = t2 & !t14;
		{
			x3 = bsl_r(t18, x5, x3);
		}
	}
	let t19 = clt_r(x2, x4);
	let t20 = live & t19;
	let mut t21: R<2> = t19;
	if any(&t20) {
		let t22: R<4>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = words2(x2);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a0, t24[j], 0u32);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[8 + j] = (t28 >> 32) as u32;
			}
			t22 = regs4(t25);
		} else {
			let t29 = splat64(a0 as usize as u64);
			let t30 = Z2;
			t22 = i70f3ea17705bc53e(l, lid0, t20, t29, x2, t30);
		}
		let t31 = eq64(t22, x1);
		t21 = bsl_r(t20, t31, t21);
	}
	let mut t32 = Z2;
	let t33 = live & t21;
	let t34 = live & !t21;
	{
		t32 = bsl_r(t33, x2, t32);
	}
	{
		let t35 = splat(4294967295u32);
		t32 = bsl_r(t34, t35, t32);
	}
	res = t32;
	return res;
}

/// `ord_a1`.
pub(super) unsafe fn i5675dbdf6fc23d58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(104usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i81a1ec6efbb41758(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

