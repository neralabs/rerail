//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `atoms_end`.
pub(super) unsafe fn i3ef2e6037b3adfc2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = i7cfc61b6699ca9a1(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat64(8u64) * x1;
	let t2 = splat64(t0) + t1;
	let t3 = cat_w(live, live);
	let t4 = t2 & t3;
	let t5 = splat64(a0 as usize as u64) + t4;
	res = lda_u64(t5, live);
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i3f15d8cd314a8849(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fe08d48ea67c4b6(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = iacc0376d5c03f15b(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `cache_col`.
pub(super) unsafe fn i3f58c4cdc71b408e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = t1 + splat64(8u64);
	let t3 = t2 + splat64(2u32.wrapping_mul(x2) as u64);
	res = lda_u16(t3, live);
	return res;
}

/// `k0_args`.
pub(super) unsafe fn i3f5adaadc600b6c8(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let mut x8 = [[0u8; 48]; 8];
	let [mut x7, mut x9] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	x7 = i5cc56717bc2e52cd(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z2;
		let t4 = ic5ed237f336de9ae(l, lid0, t0, &mut (*x0), x7);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			loop {
				let t8 = words2(t7);
				for j in 0..8 { if t8[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t9 = iota(0u32);
				let t10 = words2(t9);
				stj_u64(t7, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
				let t11 = cat_w(lo(x2), Z2);
				let t12 = words2(t9);
				stj_u64(t7, t11, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
				let t13 = words2(t9);
				stj_u64(t7, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
				let t14 = splat64(((-1i32) as i64) as u64);
				let t15 = words2(t9);
				stj_u64(t7, t14, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
				let t16 = x6 + splat64(1i64 as u64);
				let t17 = x6;
				x6 = bsl_w(t7, t16, x6);
				let t18 = words2(t9);
				stj_u64(t7, t17, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 48));
				let t19 = cat_w(lo(x7), Z2);
				let t20 = words2(t9);
				stj_u64(t7, t19, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t20[j] as usize * 48));
				let t21 = bits(&t7);
				if t21.count_ones() <= 2 {
					let mut t22 = t21;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t24 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
						let t25 = splat64(t23 as usize as u64);
						i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t24, 2u32, t25);
					}
				} else {
					let t26 = iota(x1i);
					let t27: R<2> = R(core::array::from_fn(|r| vmulq_u32(t26[r], vdupq_n_u32(136))));
					let t28: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t26[r], vdupq_n_u32(136))));
					let t29 = cat_w(lo(t27), lo(t28));
					let t30 = splat64(x1b as usize as u64) + t29;
					let t31 = cat_w(lo(t30), hi(t30));
					let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48))));
					let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48))));
					let t34 = cat_w(lo(t32), lo(t33));
					let t35 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t34;
					let t36 = cat_w(lo(t35), hi(t35));
					i6876e7e4e970b30c(l, lid0, t7, t31, 2u32, t36);
				}
				if !(0i32 != 0) { break; }
			}
			let mut t37 = t7;
			loop {
				x9 = i71749e031f5422a0(l, lid0, t37, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t38 = cne_r(x9, t1);
				let t39 = t37 & t38;
				{
					res = bsl_r(t39, x9, res);
					live = live & !t39;
				}
				t37 = t37 & live;
				if any(&t37) {
					let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t37 = t37 & t40;
				}
				if !any(&t37) { break; }
			}
		}
		let t41 = t0 & live;
		let t42 = i34e6a310e51cb9a3(l, lid0, t41, &mut (*x0), x4, x7);
		x7 = bsl_r(t41, t42, x7);
		t0 = t0 & live;
	}
	if any(&live) {
		let t43 = splat(4294967295u32);
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `k0_total`.
pub(super) unsafe fn i3f99d7c884144aec(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(400u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u32(t5, live);
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn i3fafef5e32233440(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: *const u8) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = bits(&t2);
		if t3 != 0 {
		    let j = 31 - t3.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words2(x0)[j]);
		}
		let t4 = splat(1u32);
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(2048u32);
		let t6 = clt_r(x0, t5);
		let t7 = live & t6;
		if any(&t7) {
			let t8: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t9 = splat(192u32);
			let t10 = t9 | t8;
			let t11 = splat(63u32);
			let t12 = x0 & t11;
			let t13 = t0 | t12;
			let t14: R<2> = R(core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t15 = t10 | t14;
			let t16 = bits(&t7);
			if t16 != 0 {
			    let j = 31 - t16.leading_zeros() as usize;
			    (x1 as *mut u32).write_unaligned(words2(t15)[j]);
			}
			let t17 = splat(2u32);
			res = bsl_r(t7, t17, res);
			live = live & !t7;
		}
		if any(&live) {
			let t18 = splat(65536u32);
			let t19 = clt_r(x0, t18);
			let t20 = live & t19;
			if any(&t20) {
				let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t22 = splat(224u32);
				let t23 = t22 | t21;
				let t24: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t25 = splat(63u32);
				let t26 = t24 & t25;
				let t27 = t0 | t26;
				let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t29 = t23 | t28;
				let t30 = x0 & t25;
				let t31 = t0 | t30;
				let t32: R<2> = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t33 = t29 | t32;
				let t34 = bits(&t20);
				if t34 != 0 {
				    let j = 31 - t34.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words2(t33)[j]);
				}
				let t35 = splat(3u32);
				res = bsl_r(t20, t35, res);
				live = live & !t20;
			}
			if any(&live) {
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t37 = splat(240u32);
				let t38 = t37 | t36;
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t40 = splat(63u32);
				let t41 = t39 & t40;
				let t42 = t0 | t41;
				let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t44 = t38 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t46 = t45 & t40;
				let t47 = t0 | t46;
				let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t49 = t44 | t48;
				let t50 = x0 & t40;
				let t51 = t0 | t50;
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t53 = t49 | t52;
				let t54 = bits(&live);
				if t54 != 0 {
				    let j = 31 - t54.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words2(t53)[j]);
				}
				let t55 = splat(4u32);
				res = bsl_r(live, t55, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i3fe08d48ea67c4b6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1a3fb4dd00962ab8(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i404005bbc0bf0ff4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x16, mut x25] = [Z2; 5];
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z4; 14];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u64;
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u64));
	x7 = lda_u32(t1, live);
	x8 = sx64(x7);
	x9 = x4.wrapping_add(112u64);
	x10 = x9 & 18446744073709551608u64;
	x11 = x8 * splat64(8u64);
	x12 = splat64(x10) + x11;
	x13 = cat_w(lo(x5), Z2);
	x14 = x13 * splat64(120u64);
	x15 = x12 + x14;
	let t2 = x15 + splat64(40u64);
	let t3 = x0 + t2;
	x16 = lda_u32(t3, live);
	x17 = sx64(x16);
	x18 = x15 + splat64(40u64);
	x19 = x18 & splat64(18446744073709551612u64);
	x20 = x17 * splat64(4u64);
	x21 = x19 + x20;
	x22 = cat_w(lo(x6), Z2);
	x23 = x22 * splat64(4u64);
	x24 = x21 + x23;
	let t4 = x0 + x24;
	x25 = lda_u32(t4, live);
	res = x25;
	return res;
}

/// `state_end`.
pub(super) unsafe fn i4078bf743bdd38fa(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = i863d58e2cddbc513(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(7);
		let t8 = words2(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `src_written`.
pub(super) unsafe fn i40a1ef9af2ddec20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x2 = 0u32;
	loop {
		let t0 = iota(x0i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
		let t3 = t2 + splat64(24u64);
		let t4 = lda_u32(t3, live);
		let t5 = splat(x2);
		let t6 = clt_r(t5, t4);
		let t7 = t6 & live;
		if !any(&t7) { break; }
		let t8 = live & x1;
		let mut t9: R<2> = x1;
		if any(&t8) {
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
			let t12: R<2>;
			let t13 = bits(&t8);
			if t13.count_ones() <= 2 {
				let t14 = words4(t11);
				let mut t15 = [0u32; 8];
				let mut t16 = t13;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = splat64((((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8) as usize as u64);
					let t18 = ie9863a6d6cb49d5e(l, lid0, splat(u32::MAX), t17, x2);
					t15[j] = vgetq_lane_u32::<0>(t18[0]);
				}
				t12 = regs2(t15);
			} else {
				t12 = ie9863a6d6cb49d5e(l, lid0, t8, t11, x2);
			}
			let t19 = splat(8u32);
			let t20 = ceq_r(t12, t19);
			t9 = bsl_r(t8, t20, t9);
		}
		x1 = t9;
		let t21 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t22 = iota(x0i);
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 40);
	let t25 = t24 + splat64(12u64);
	let t26 = lda_u32(t25, live);
	let t27 = Z2;
	let t28 = ceq_r(t26, t27);
	let t29 = x1 & t28;
	let t30 = ix_on(live, t22);
	let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 40);
	let t32 = t31 + splat64(8u64);
	let t33 = lda_u32(t32, live);
	let t34 = ceq_r(t33, t27);
	let t35 = t29 & t34;
	let t36 = live & t35;
	let mut t37: R<2> = t35;
	if any(&t36) {
		let t38: R<2>;
		let t39 = bits(&t36);
		if t39.count_ones() <= 2 {
			let mut t40 = [0u32; 8];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
				t40[j] = t42;
			}
			t38 = regs2(t40);
		} else {
			t38 = i44320737b8ba6a8a(l, lid0, t36, x0b, x0i);
		}
		let t43 = splat(16u32);
		let t44 = cle_r(t38, t43);
		t37 = bsl_r(t36, t44, t37);
	}
	res = t37;
	return res;
}

/// `consolidate_sketch_items_n`.
pub(super) unsafe fn i40f74f97c79241b1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i44320737b8ba6a8a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `text_in`.
pub(super) unsafe fn i4184d0be8b955660(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> [[u8; 24]; 8] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z2; 2];
	let mut x3_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x3_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x3_0, live);
	let t1 = Z2;
	x3_8 = t1;
	x3_12 = t1;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	let t2 = addrs_w(x3_0, live);
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t3 = [[0u8; 24]; 8];
	let t4 = words4(x3_0);
	let t5 = words2(x3_8);
	let t6 = words2(x3_12);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_rows_len`.
pub(super) unsafe fn i41f0833f903b59dc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut x2: u64 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = x0 + splat64(x2);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn i422cd1008b1772c0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ifbeb7521439a16c4(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_doc`.
pub(super) unsafe fn i426642d9cd6d75ec(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = x1 + cat_w(t7, Z2);
	let t9 = lda_u64(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = i85bc70d2d1fc67db(l, lid0, live, t11, t10);
	let t13 = t0 * x3;
	let t14 = splat(4u32);
	let t15 = t13 + t14;
	let t16 = t0 * t15;
	let t17 = t5 + t16;
	let t18: R<2> = lo(t17);
	let t19 = x1 + cat_w(t18, Z2);
	let t20 = lda_u64(t19, live);
	let t21 = t0 * x3;
	let t22 = splat(2u32);
	let t23 = t21 + t22;
	let t24 = t0 * t23;
	let t25 = t5 + t24;
	let t26: R<2> = lo(t25);
	let t27 = x1 + cat_w(t26, Z2);
	let t28 = lda_u64(t27, live);
	let t29: R<2> = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = i85bc70d2d1fc67db(l, lid0, live, t30, t29);
	let t32 = t0 * x3;
	let t33 = splat(6u32);
	let t34 = t32 + t33;
	let t35 = t0 * t34;
	let t36 = t5 + t35;
	let t37: R<2> = lo(t36);
	let t38 = x1 + cat_w(t37, Z2);
	let t39 = lda_u64(t38, live);
	let t40 = t0 * x3;
	let t41 = splat(3u32);
	let t42 = t40 + t41;
	let t43 = t0 * t42;
	let t44 = t5 + t43;
	let t45: R<2> = lo(t44);
	let t46 = x1 + cat_w(t45, Z2);
	let t47 = lda_u64(t46, live);
	let t48: R<2> = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = i85bc70d2d1fc67db(l, lid0, live, t49, t48);
	let t51 = i4c8fadfa41542ed9(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..8 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `src_get`.
pub(super) unsafe fn i426bb44b974f3d47(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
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
				let t14 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t15 = splat(t10[j]);
				let t16 = splat(t11[j]);
				let t17 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t14, t15, t16);
				t12[j] = vgetq_lane_u32::<0>(t17[0]);
				t12[8 + j] = vgetq_lane_u32::<0>(t17[2]);
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t18 = i449de0273c10b30c(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t19 = Z4;
		let t20 = live & x4;
		let t21 = live & !x4;
		if any(&t20) {
			let t22 = ix_on(t20, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 40);
			let t24 = ix_on(t20, t0);
			let t25 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 40);
			let t26 = icd93a33c675e0c2e(l, lid0, t20, t23, t25, x3, x2);
			t19 = bsl_w(t20, t26, t19);
		}
		if any(&t21) {
			let t27 = i71591a01e8273231(l, lid0, t21, t18.as_ptr() as *const u8, 0u32, x3, x2);
			t19 = bsl_w(t21, t27, t19);
		}
		res = bsl_w(live, t19, res);
		live = live & !live;
	}
	res
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn i429128dd5ffbd231(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = ix_on(live, t18);
		let t37 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t36, 64);
		let t38 = t37 + splat64(20u64);
		let t39 = lda_u32(t38, live);
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any(&t41) {
			i6ef9374565386c70(l, lid0, t41, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t42 = i64061235876550ca(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t43 = clt_r(x9, t42);
		let t44 = live & t43;
		if any(&t44) {
			let t45 = ix_on(t44, t18);
			let t46 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t45, 64);
			let t47 = ix_on(t44, t18);
			let t48 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t47, 64);
			let t49 = i4b04de308366e025(l, lid0, t44, t21.as_ptr() as *const u8, 0u32);
			let t50: R<2>;
			let t51 = bits(&t44);
			if t51.count_ones() <= 2 {
				let mut t52 = [0u32; 8];
				let mut t53 = t51;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t55 = i09079509f58307b1(l, lid0, splat(u32::MAX), t54);
					t52[j] = t55;
				}
				t50 = regs2(t52);
			} else {
				t50 = i64061235876550ca(l, lid0, t44, t21.as_ptr() as *const u8, 0u32);
			}
			let t56: R<2>;
			let t57 = bits(&t44);
			if t57.count_ones() <= 2 {
				let t58 = words2(t50);
				let t59 = words2(x9);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62: *const u8 = ((t49.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t63 = splat(t58[j]);
					let t64 = splat(t59[j]);
					let t65 = ia6be097d752ed5af(l, lid0, splat(u32::MAX), t62, t63, t64);
					t60[j] = vgetq_lane_u32::<0>(t65[0]);
				}
				t56 = regs2(t60);
			} else {
				t56 = i157ecfc68af9a78f(l, lid0, t44, t49.as_ptr() as *const u8, 0u32, t50, x9);
			}
			let t66 = splat(4u32);
			let t67 = t66 * t56;
			let t68 = t48 + t67;
			let t69: R<2> = lo(t68);
			let t70 = t46 + cat_w(t69, Z2);
			sta_u32(t70, t44, x9);
		}
		let t71 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t72 = ix_on(live, t18);
		let t73 = ld_u32((t71.as_ptr() as *const u8) as *const u8, t72, 184);
		let t74 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t75 = t73 * t74;
		let t76 = clt_r(x9, t75);
		let t77 = live & t76;
		if any(&t77) {
			let t78 = ix_on(t77, t18);
			let t79 = ld_u64((t35.as_ptr() as *const u8) as *const u8, t78, 40);
			let t80 = ix_on(t77, t18);
			let t81 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t80, 40);
			let t82 = i0281f153c182b400(l, lid0, t77, t14.as_ptr() as *const u8, 0u32, x12);
			let t83 = ibceab667c14e2703(l, lid0, t77, t35.as_ptr() as *const u8, 0u32, t82.as_ptr() as *const u8, 0u32);
			let t84 = i803995b7480c73df(l, lid0, t77, t14.as_ptr() as *const u8, 0u32);
			let t85 = ix_on(t77, t18);
			let t86 = ld_u32((t84.as_ptr() as *const u8) as *const u8, t85, 184);
			let t87: R<2>;
			let t88 = bits(&t77);
			if t88.count_ones() <= 2 {
				let mut t89 = [0u32; 8];
				let mut t90 = t88;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					let t91: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t92 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t91);
					t89[j] = t92;
				}
				t87 = regs2(t89);
			} else {
				t87 = i85c279888c4e1613(l, lid0, t77, t21.as_ptr() as *const u8, 0u32);
			}
			let t93 = t86 * t87;
			let t94: R<2>;
			let t95 = bits(&t77);
			if t95.count_ones() <= 2 {
				let t96 = words2(t93);
				let t97 = words2(x9);
				let mut t98 = [0u32; 8];
				let mut t99 = t95;
				while t99 != 0 {
					let j = t99.trailing_zeros() as usize;
					t99 &= t99 - 1;
					let t100: *const u8 = ((t83.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t101 = splat(t96[j]);
					let t102 = splat(t97[j]);
					let t103 = ib7764f9b0ad3c25e(l, lid0, splat(u32::MAX), t100, t101, t102);
					t98[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t94 = regs2(t98);
			} else {
				t94 = if95245555cc42bd1(l, lid0, t77, t83.as_ptr() as *const u8, 0u32, t93, x9);
			}
			let t104 = splat(4u32);
			let t105 = t104 * t94;
			let t106 = t81 + t105;
			let t107: R<2> = lo(t106);
			let t108 = t79 + cat_w(t107, Z2);
			sta_u32(t108, t77, x9);
		}
	}
}

/// `clif_f16_side`.
pub(super) unsafe fn i42df04e4aa0347fb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t2 = splat(4u32);
	let t3 = x6 * t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = x6 * t2;
	let t6 = t5 + t2;
	let t7 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = t8 + t9;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = x6 * t2;
	let t12 = x9 - t11;
	x10 = if09668606600aa7b(l, lid0, live, t2, t12);
	let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t14 = splat(3u32);
	x11 = t13 & t14;
	let t15 = Z2;
	let t16 = ceq_r(x11, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = x11 - t20;
		let t22 = splat(2u32);
		let t23 = t22 * t21;
		let t24 = x7 + t23;
		let t25: R<2>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = words2(t24);
			let t28 = words2(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = splat(t27[j]);
				let t32 = splat(t28[j]);
				let t33 = if09668606600aa7b(l, lid0, splat(u32::MAX), t31, t32);
				t29[j] = vgetq_lane_u32::<0>(t33[0]);
			}
			t25 = regs2(t29);
		} else {
			t25 = if09668606600aa7b(l, lid0, t19, t24, x8);
		}
		let t34 = i7156d73922a7b8ca(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t35: R<2> = lo(t34);
		t17 = bsl_r(t19, t35, t17);
	}
	x12 = t17;
	let t36 = splat(2u32);
	let t37 = t36 * x11;
	let t38 = x7 + t37;
	let t39 = if09668606600aa7b(l, lid0, live, t38, x8);
	let t40 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t39, 2u32);
	x13 = lo(t40);
	let t41 = t36 * x10;
	x14 = x7 + t41;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t42: R<2> = lo(x15);
	x17 = cat_w(t42, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t43 = live;
	loop {
		let t44 = clt_r(x19, x13);
		t43 = t43 & t44;
		if !any(&t43) { break; }
		let t45 = x14 + x19;
		let t46: R<2>;
		let t47 = bits(&t43);
		if t47.count_ones() <= 2 {
			let t48 = words2(t45);
			let t49 = words2(x8);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = splat(t48[j]);
				let t53 = splat(t49[j]);
				let t54 = if09668606600aa7b(l, lid0, splat(u32::MAX), t52, t53);
				t50[j] = vgetq_lane_u32::<0>(t54[0]);
			}
			t46 = regs2(t50);
		} else {
			t46 = if09668606600aa7b(l, lid0, t43, t45, x8);
		}
		x20 = i7156d73922a7b8ca(l, lid0, t43, x0, &mut (*x1), x4, t46, 8u32);
		let t55 = x20 | splat64(x16);
		let t56 = x17 & splat64(!x16);
		x21 = t55 - t56;
		let t57: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t58 = t57 & x17;
		let t59 = x20 ^ x17;
		let t60 = !t59;
		let t61 = !x21;
		let t62 = t60 & t61;
		let t63 = t58 | t62;
		x22 = splat64(x16) & t63;
		x23 = x13 - x19;
		let t64 = splat(8u32);
		let t65 = cge_r(x23, t64);
		let mut t66 = Z4;
		let t67 = t43 & t65;
		let t68 = t43 & !t65;
		{
			t66 = bsl_w(t67, x22, t66);
		}
		{
			let t69 = t64 * x23;
			let t70: R<2> = lo(t69);
			let t71 = shlv64(splat64(1u64), t70);
			let t72 = t71 - splat64(1u64);
			let t73 = x22 & t72;
			t66 = bsl_w(t68, t73, t66);
		}
		let t74: R<2>;
		let t75 = bits(&t43);
		if t75.count_ones() <= 2 {
			let t76 = words4(t66);
			let mut t77 = [0u32; 8];
			let mut t78 = t75;
			while t78 != 0 {
				let j = t78.trailing_zeros() as usize;
				t78 &= t78 - 1;
				let t79 = splat64((t76[8 + j] as u64) << 32 | t76[j] as u64);
				let t80 = i4b09f1674e15d1ae(l, lid0, splat(u32::MAX), t79);
				t77[j] = vgetq_lane_u32::<0>(t80[0]);
			}
			t74 = regs2(t77);
		} else {
			t74 = i4b09f1674e15d1ae(l, lid0, t43, t66);
		}
		let t81 = x18 + t74;
		x18 = bsl_r(t43, t81, x18);
		let t82 = t43 & live;
		x19 = x19 + t64;
	}
	x12 = x18;
	let t83 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t84: R<2> = R(core::array::from_fn(|r| vshlq_u32(t83[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t85 = splat(15u32);
	x24 = t84 & t85;
	let t86 = splat(1u32);
	let t87 = x10 - t86;
	let t88 = t36 * t87;
	let t89 = x7 + t88;
	let t90 = if09668606600aa7b(l, lid0, live, t89, x8);
	let t91 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t90, 2u32);
	x25 = lo(t91);
	let t92 = x14 + x25;
	let t93 = x12 * x24;
	let t94 = t92 + t93;
	x26 = if09668606600aa7b(l, lid0, live, t94, x8);
	let t95 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t96 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t95 & t96;
	return res;
}

/// `docs_len`.
#[inline]
pub(super) unsafe fn i42e747b7a081e899(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `merge_sort_inner`.
pub(super) unsafe fn i4387d11457dec740(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16] = [Z2; 3];
	let [mut x12, mut x11_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = ix_on(live, t18);
		x11_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t22, 64);
		let t23 = addrs_w(x11_0, live);
		let t24 = ix_on(live, t18);
		x11_16 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16) as *const u8, t24, 64);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t27 = addrs_w(x12, live);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = idbdf0739d3db405b(l, lid0, live, t14.as_ptr() as *const u8, 0u32, t29, x9);
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = x11_16 + t32;
		let t34: R<2> = lo(t33);
		let t35 = x11_0 + cat_w(t34, Z2);
		sta_u32(t35, live, x9);
	}
}

/// `merge_ranges_inner`.
pub(super) unsafe fn i43b73a96670bb29a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = i44320737b8ba6a8a(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t37 = t36 + t1;
		let t38 = clt_r(x9, t37);
		let t39 = live & t38;
		if any(&t39) {
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let mut t42 = [0u32; 8];
				let mut t43 = t41;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t45 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t44);
					t42[j] = t45;
				}
				t40 = regs2(t42);
			} else {
				t40 = i44320737b8ba6a8a(l, lid0, t39, t14.as_ptr() as *const u8, 0u32);
			}
			let t46 = ic98630a5463dc2aa(l, lid0, t39, x12, t40);
			let t47 = bits(&t39);
			if t47.count_ones() <= 2 {
				let t48 = words4(x12);
				let t49 = words2(x9);
				let mut t50 = t47;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t52: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
					let t53 = splat64((((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8) as usize as u64);
					let t54 = splat(t49[j]);
					ida58307ab92ba0eb(l, lid0, splat(u32::MAX), t53, t51, t52, t54);
				}
			} else {
				i25d0fbc36e59ad03(l, lid0, t39, x12, t35.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, x9);
			}
		}
		let t55 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t18);
		let t57 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 184);
		let t58 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t59 = t57 * t58;
		let t60 = clt_r(x9, t59);
		let t61 = live & t60;
		if any(&t61) {
			let t62 = i0281f153c182b400(l, lid0, t61, t14.as_ptr() as *const u8, 0u32, x12);
			let t63 = ix_on(t61, t18);
			let t64 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t63, 64);
			let t65 = ix_on(t61, t18);
			let t66 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 40);
			let t67 = ix_on(t61, t18);
			let t68 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t67, 40);
			let t69: R<2>;
			let t70 = bits(&t61);
			if t70.count_ones() <= 2 {
				let t71 = words4(t64);
				let t72 = words2(t66);
				let t73 = words2(t68);
				let mut t74 = [0u32; 8];
				let mut t75 = t70;
				while t75 != 0 {
					let j = t75.trailing_zeros() as usize;
					t75 &= t75 - 1;
					let t76 = splat64((((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8) as usize as u64);
					let t77 = splat(32u32);
					let t78 = splat(t72[j]);
					let t79 = splat(t73[j]);
					let t80 = i7b686d80dd133358(l, lid0, splat(u32::MAX), t76, t77, t78, t79);
					t74[j] = vgetq_lane_u32::<0>(t80[0]);
				}
				t69 = regs2(t74);
			} else {
				let t81 = splat(32u32);
				t69 = i7b686d80dd133358(l, lid0, t61, t64, t81, t66, t68);
			}
			let t82 = bits(&t61);
			if t82.count_ones() <= 2 {
				let t83 = words4(x12);
				let t84 = words2(t69);
				let t85 = words2(x9);
				let mut t86 = t82;
				while t86 != 0 {
					let j = t86.trailing_zeros() as usize;
					t86 &= t86 - 1;
					let t87: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t88: *const u8 = ((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					let t89 = splat64((((t83[8 + j] as u64) << 32 | t83[j] as u64) as usize as *const u8) as usize as u64);
					let t90 = splat(t84[j]);
					let t91 = splat(t85[j]);
					ia436286ec6331534(l, lid0, splat(u32::MAX), t89, t87, t88, t90, t91);
				}
			} else {
				i0d2cbff254c05351(l, lid0, t61, x12, t35.as_ptr() as *const u8, 0u32, t62.as_ptr() as *const u8, 0u32, t69, x9);
			}
		}
	}
}

/// `consolidate_count_items_n`.
pub(super) unsafe fn i43cc84ada4f688c5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x7_12, mut x6_36] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn i43e2d23726ae3b3d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ic9f4db246971c517(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t14 = ix_on(live, t4);
		let t15 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t14, 64);
		let t16: R<4>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(t15);
			let t19 = words2(x3);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat64((((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8) as usize as u64);
				let t23 = splat(t19[j]);
				let t24 = splat(5u32);
				let t25 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t22, t23, t24);
				t20[j] = vgetq_lane_u32::<0>(t25[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t25[2]);
			}
			t16 = regs4(t20);
		} else {
			let t26 = splat(5u32);
			t16 = ifae7371b4c1011fc(l, lid0, live, t15, x3, t26);
		}
		let t27: R<2> = lo(t16);
		x4 = t7 + t27;
		let t28 = ix_on(live, t4);
		let t29 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t28, 64);
		let t30: R<4>;
		let t31 = bits(&live);
		if t31.count_ones() <= 2 {
			let t32 = words4(t29);
			let t33 = words2(x3);
			let mut t34 = [0u32; 16];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = splat64((((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as usize as u64);
				let t37 = splat(t33[j]);
				let t38 = splat(3u32);
				let t39 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t36, t37, t38);
				t34[j] = vgetq_lane_u32::<0>(t39[0]);
				t34[8 + j] = vgetq_lane_u32::<0>(t39[2]);
			}
			t30 = regs4(t34);
		} else {
			let t40 = splat(3u32);
			t30 = ifae7371b4c1011fc(l, lid0, live, t29, x3, t40);
		}
		x5 = lo(t30);
		x6 = x4;
		x7 = x4 + x5;
		let mut t41 = live;
		loop {
			let t42 = clt_r(x6, x7);
			t41 = t41 & t42;
			if !any(&t41) { break; }
			let t43 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t43[r], vdupq_n_s32(-1))));
			let t44 = ix_on(t41, t4);
			let t45 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t44, 64);
			i44c231b308580042(l, lid0, t41, t45, 1u32);
			let t46 = ix_on(t41, t4);
			let t47 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t46, 64);
			let t48: R<4>;
			let t49 = bits(&t41);
			if t49.count_ones() <= 2 {
				let t50 = words4(t47);
				let t51 = words2(x8);
				let mut t52 = [0u32; 16];
				let mut t53 = t49;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = splat64((((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
					let t55 = splat(t51[j]);
					let t56 = splat(1u32);
					let t57 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t54, t55, t56);
					t52[j] = vgetq_lane_u32::<0>(t57[0]);
					t52[8 + j] = vgetq_lane_u32::<0>(t57[2]);
				}
				t48 = regs4(t52);
			} else {
				let t58 = splat(1u32);
				t48 = ifae7371b4c1011fc(l, lid0, t41, t47, x8, t58);
			}
			let t59: R<2> = lo(t48);
			let t60 = clt_r(t59, x2);
			let t61 = t41 & t60;
			{
				let t62 = splat(1u32);
				let t63 = x8 + t62;
				x6 = bsl_r(t61, t63, x6);
			}
			let t64 = t41 & !t60;
			{
				x7 = bsl_r(t64, x8, x7);
			}
		}
		let t65 = x4 + x5;
		let t66 = clt_r(x6, t65);
		let t67 = live & t66;
		let mut t68: R<2> = t66;
		if any(&t67) {
			let t69 = ix_on(t67, t4);
			let t70 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t69, 64);
			let t71: R<4>;
			let t72 = bits(&t67);
			if t72.count_ones() <= 2 {
				let t73 = words4(t70);
				let t74 = words2(x6);
				let mut t75 = [0u32; 16];
				let mut t76 = t72;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77 = splat64((((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8) as usize as u64);
					let t78 = splat(t74[j]);
					let t79 = splat(1u32);
					let t80 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t77, t78, t79);
					t75[j] = vgetq_lane_u32::<0>(t80[0]);
					t75[8 + j] = vgetq_lane_u32::<0>(t80[2]);
				}
				t71 = regs4(t75);
			} else {
				let t81 = splat(1u32);
				t71 = ifae7371b4c1011fc(l, lid0, t67, t70, x6, t81);
			}
			let t82: R<2> = lo(t71);
			let t83 = ceq_r(t82, x2);
			t68 = bsl_r(t67, t83, t68);
		}
		res = bsl_r(live, t68, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn i4422ea60ce7b3a92(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [Z2; 9];
	let [mut x15, mut x16, mut x17] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x15, splat(u32::MAX));
	x16 = i70be7940f727e75f(l, lid0, splat(u32::MAX), arg0, arg2);
	let t23 = addrs_w(x16, splat(u32::MAX));
	let t24 = splat64(arg0 as usize as u64);
	let t25 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t24, t25);
	let t26 = addrs_w(x17, splat(u32::MAX));
	x18 = i42e747b7a081e899(l, lid0, splat(u32::MAX), x16);
	x19 = i3f99d7c884144aec(l, lid0, splat(u32::MAX), x15, x18);
	let t27 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), x18);
	let t28 = cgt_r(x19, t0);
	let mut t29 = Z2;
	let t30 = !t28;
	{
		t29 = bsl_r(t28, x19, t29);
	}
	{
		let t31 = splat(1u32);
		t29 = bsl_r(t30, t31, t29);
	}
	let t32 = splat(40u32);
	let t33 = t32 * t29;
	let t34 = t27 + t33;
	let t35 = cat_w(lo(t34), Z2);
	let t36 = ic39b5577d2f0ba3d(l, lid0, splat(u32::MAX), arg5, 2u32, t35);
	if !(t36) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		let t37 = splat(x21);
		let t38 = clt_r(t37, x13);
		if !any(&t38) { break; }
		let t39 = x15 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64);
		let t40: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as u64 as usize));
		let t41 = ldj_u32(|j| (t40[j] as *const u8) as *const u8);
		x20 = x20 + t41;
		let t42 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t43 = i426642d9cd6d75ec(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = if3346008455946a2(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		let t44 = splat(x24);
		let t45 = clt_r(t44, x23);
		if !any(&t45) { break; }
		x25 = x9.wrapping_add(x24);
		let t46 = iota(x25);
		let t47 = clt_r(t46, x23);
		let mut t48: R<2> = t47;
		if any(&t47) {
			let t49: R<2>;
			let t50 = bits(&t47);
			if t50.count_ones() <= 2 {
				let mut t51 = [0u32; 8];
				let mut t52 = t50;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
					let t54 = splat64(t53 as usize as u64);
					let t55 = splat(x25.wrapping_add(j as u32));
					let t56 = if02aea07cc0a42ab(l, lid0, splat(u32::MAX), t54, t55);
					t51[j] = vgetq_lane_u32::<0>(t56[0]);
				}
				t49 = regs2(t51);
			} else {
				let t57 = iota(0u32);
				let t58: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(168))));
				let t59: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(168))));
				let t60 = cat_w(lo(t58), lo(t59));
				let t61 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t60;
				let t62 = cat_w(lo(t61), hi(t61));
				t49 = if02aea07cc0a42ab(l, lid0, t47, t62, t46);
			}
			t48 = bsl_r(t47, t49, t48);
		}
		x26 = t48;
		let mut t63 = Z2;
		let t64 = !x26;
		{
			let t65 = splat(1u32);
			t63 = bsl_r(x26, t65, t63);
		}
		{
			t63 = bsl_r(t64, t0, t63);
		}
		let t66 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t63, x9, x10, arg8);
		let t67 = iota(0u32);
		x27_0 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 8);
		x27_4 = ld_u32((t66.as_ptr() as *const u8).wrapping_add(4) as *const u8, t67, 8);
		{
			let t68: R<2>;
			let t69 = bits(&x26);
			if t69.count_ones() <= 2 {
				let t70 = words2(x18);
				let mut t71 = [0u32; 8];
				let mut t72 = t69;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = splat(t70[j]);
					let t74 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t73);
					t71[j] = vgetq_lane_u32::<0>(t74[0]);
				}
				t68 = regs2(t71);
			} else {
				t68 = ia4bb37e588b9217d(l, lid0, x26, x18);
			}
			let t75: R<2>;
			let t76 = bits(&x26);
			if t76.count_ones() <= 2 {
				let t77 = words4(x15);
				let t78 = words2(x18);
				let mut t79 = [0u32; 8];
				let mut t80 = t76;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = splat64((((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8) as usize as u64);
					let t82 = splat(t78[j]);
					let t83 = i3f99d7c884144aec(l, lid0, splat(u32::MAX), t81, t82);
					t79[j] = vgetq_lane_u32::<0>(t83[0]);
				}
				t75 = regs2(t79);
			} else {
				t75 = i3f99d7c884144aec(l, lid0, x26, x15, x18);
			}
			let t84 = splat(32u32);
			let t85 = t84 * t75;
			let t86 = t68 + t85;
			let t87 = x20 + x27_0;
			let t88 = splat(2u32);
			let t89 = t88 * t87;
			let t90 = t89 + t0;
			let t91 = splat(4u32);
			let t92 = t91 * t90;
			let t93 = t86 + t92;
			let t94: R<2> = lo(t93);
			let t95 = x15 + cat_w(t94, Z2);
			sta_u32(t95, x26, x13);
			let t96: R<2>;
			let t97 = bits(&x26);
			if t97.count_ones() <= 2 {
				let t98 = words2(x18);
				let mut t99 = [0u32; 8];
				let mut t100 = t97;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = splat(t98[j]);
					let t102 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t101);
					t99[j] = vgetq_lane_u32::<0>(t102[0]);
				}
				t96 = regs2(t99);
			} else {
				t96 = ia4bb37e588b9217d(l, lid0, x26, x18);
			}
			let t103: R<2>;
			let t104 = bits(&x26);
			if t104.count_ones() <= 2 {
				let t105 = words4(x15);
				let t106 = words2(x18);
				let mut t107 = [0u32; 8];
				let mut t108 = t104;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109 = splat64((((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8) as usize as u64);
					let t110 = splat(t106[j]);
					let t111 = i3f99d7c884144aec(l, lid0, splat(u32::MAX), t109, t110);
					t107[j] = vgetq_lane_u32::<0>(t111[0]);
				}
				t103 = regs2(t107);
			} else {
				t103 = i3f99d7c884144aec(l, lid0, x26, x15, x18);
			}
			let t112 = t84 * t103;
			let t113 = t96 + t112;
			let t114 = x20 + x27_0;
			let t115 = t88 * t114;
			let t116 = splat(1u32);
			let t117 = t115 + t116;
			let t118 = t91 * t117;
			let t119 = t113 + t118;
			let t120: R<2> = lo(t119);
			let t121 = x15 + cat_w(t120, Z2);
			sta_u32(t121, x26, t46);
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `phase_freeze`.
pub(super) unsafe fn i442771ac1d4c7d5b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i7e9ddf756fd72bc6(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t2, 40);
	let t4 = t3 + splat64(48u64);
	let t5 = lda_u8(t4, live);
	let t6 = i803995b7480c73df(l, lid0, live, x0b, x0i);
	let t7 = iota(0u32);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
	i7a90c79964fffb49(l, lid0, live, x1, t0, t5, t9);
	let t10 = ib5943c7806a6750c(l, lid0, live, x1);
	let t11 = Z2;
	i7a90c79964fffb49(l, lid0, live, x1, t10, t11, t11);
	let t12 = i0cfbf23dbc87b2ca(l, lid0, live, x1);
	i7a90c79964fffb49(l, lid0, live, x1, t12, t11, t11);
}

/// `src_arity`.
pub(super) unsafe fn i44320737b8ba6a8a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `ix_place_pass`.
pub(super) unsafe fn i4439ea0327d26e43(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i7b686d80dd133358(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x3 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = i3bce37f42057272a(l, lid0, live, x0, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x3 + cat_w(t13, Z2);
	sta_u32(t14, live, t7);
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn i448adf07d9fca1f4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [Z2; 6];
	let [mut x15, mut x16, mut x17] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x15, splat(u32::MAX));
	x16 = i70be7940f727e75f(l, lid0, splat(u32::MAX), arg0, arg2);
	let t23 = addrs_w(x16, splat(u32::MAX));
	let t24 = splat64(arg0 as usize as u64);
	let t25 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t24, t25);
	let t26 = addrs_w(x17, splat(u32::MAX));
	x18 = i42e747b7a081e899(l, lid0, splat(u32::MAX), x16);
	let t27 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), x18);
	let t28 = cat_w(lo(t27), Z2);
	let t29 = ic39b5577d2f0ba3d(l, lid0, splat(u32::MAX), arg5, 2u32, t28);
	if !(t29) {
		return;
	}
	let t30 = ceq_r(x13, t0);
	let t31 = iota(x9);
	let t32 = ceq_r(t31, t0);
	let t33 = t30 & t32;
	if any(&t33) {
		let t34: R<4>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 16];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat64(arg0 as usize as u64);
				let t39 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t40 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
				t36[8 + j] = vgetq_lane_u32::<0>(t40[2]);
			}
			t34 = regs4(t36);
		} else {
			let t41 = splat64(arg0 as usize as u64);
			let t42 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t34 = i85bc70d2d1fc67db(l, lid0, t33, t41, t42);
		}
		let t43 = if27bf974fa23f35c(l, lid0, t33, t34);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t44: R<2>;
			let t45 = bits(&t33);
			if t45.count_ones() <= 2 {
				let t46 = words4(x17);
				let mut t47 = [0u32; 8];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = splat64((((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8) as usize as u64);
					let t50 = i0b3293532b113252(l, lid0, splat(u32::MAX), t49);
					t47[j] = vgetq_lane_u32::<0>(t50[0]);
				}
				t44 = regs2(t47);
			} else {
				t44 = i0b3293532b113252(l, lid0, t33, x17);
			}
			let t51 = splat(3u32);
			let t52 = t44 - t51;
			let t53 = splat(x20);
			let t54 = t52 + t53;
			let t55 = ibef4860cc9073cb2(l, lid0, t33, x17, t54);
			let t56: R<4>;
			let t57 = bits(&t33);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60: *const u8 = ((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t61 = i9dea96b08d7ce4b8(l, lid0, splat(u32::MAX), t60);
					t58[j] = vgetq_lane_u32::<0>(t61[0]);
					t58[8 + j] = vgetq_lane_u32::<0>(t61[2]);
				}
				t56 = regs4(t58);
			} else {
				t56 = i04ec4068530168dd(l, lid0, t33, t55.as_ptr() as *const u8, 0u32);
			}
			let t62: R<2>;
			let t63 = bits(&t33);
			if t63.count_ones() <= 2 {
				let t64 = words4(t56);
				let mut t65 = [0u32; 8];
				let mut t66 = t63;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t68: *const u8 = ((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t69 = splat64((t64[8 + j] as u64) << 32 | t64[j] as u64);
					let t70 = i0c9df1e9f611f822(l, lid0, splat(u32::MAX), t67, t68, t69);
					t65[j] = vgetq_lane_u32::<0>(t70[0]);
				}
				t62 = regs2(t65);
			} else {
				t62 = i5efa6e2defe81bd8(l, lid0, t33, t43.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32, t56);
			}
			x22 = t62;
			let t71 = splat(4294967295u32);
			let t72 = ceq_r(x22, t71);
			let mut t73 = Z2;
			let t74 = t33 & t72;
			let t75 = t33 & !t72;
			{
				t73 = bsl_r(t74, t0, t73);
			}
			{
				t73 = bsl_r(t75, x22, t73);
			}
			let t76 = x15 + splat64(384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
			let t77: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
			sta_u32(t76, t33, t73);
			let t78 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t79 = i426642d9cd6d75ec(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = if3346008455946a2(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t80 = live;
	loop {
		let t81 = iota(x26);
		let t82 = clt_r(t81, x25);
		t80 = t80 & t82;
		if !any(&t80) { break; }
		let t83: R<2>;
		let t84 = bits(&t80);
		if t84.count_ones() <= 2 {
			let mut t85 = [0u32; 8];
			let mut t86 = t84;
			while t86 != 0 {
				let j = t86.trailing_zeros() as usize;
				t86 &= t86 - 1;
				let t87: *const u8 = ((t79.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t88 = splat64(t87 as usize as u64);
				let t89 = splat(x26.wrapping_add(j as u32));
				let t90 = if02aea07cc0a42ab(l, lid0, splat(u32::MAX), t88, t89);
				t85[j] = vgetq_lane_u32::<0>(t90[0]);
			}
			t83 = regs2(t85);
		} else {
			let t91 = iota(0u32);
			let t92: R<2> = R(core::array::from_fn(|r| vmulq_u32(t91[r], vdupq_n_u32(168))));
			let t93: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t91[r], vdupq_n_u32(168))));
			let t94 = cat_w(lo(t92), lo(t93));
			let t95 = splat64((t79.as_ptr() as *const u8) as usize as u64) + t94;
			let t96 = cat_w(lo(t95), hi(t95));
			t83 = if02aea07cc0a42ab(l, lid0, t80, t96, t81);
		}
		let mut t97 = Z2;
		let t98 = t80 & t83;
		let t99 = t80 & !t83;
		{
			let t100 = splat(1u32);
			t97 = bsl_r(t98, t100, t97);
		}
		{
			t97 = bsl_r(t99, t0, t97);
		}
		let t101 = x24 + t97;
		x24 = bsl_r(t80, t101, x24);
		let t102 = t80 & live;
		x26 = x26.wrapping_add(x10);
	}
	let t103 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t103);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t104 = ceq_r(t31, t0);
		let t105 = live & t104;
		{
			let t106 = splat(4u32);
			let t107 = t106 * x13;
			let t108 = splat(400u32);
			let t109 = t108 + t107;
			let t110: R<2> = lo(t109);
			let t111 = x15 + cat_w(t110, Z2);
			sta_u32(t111, t105, x24);
		}
	}
}

/// `src_item`.
pub(super) unsafe fn i449de0273c10b30c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 64]; 8] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z2; 16];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 40);
	let t5 = i4f33b62979af996e(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on(live, t6);
	x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on(live, t6);
	x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on(live, t6);
	x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on(live, t6);
	x4_16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w(x4_16, live);
	let t13 = ix_on(live, t6);
	x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on(live, t6);
	x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on(live, t6);
	x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on(live, t6);
	x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on(live, t6);
	x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on(live, t6);
	x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on(live, t6);
	x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on(live, t6);
	x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on(live, t6);
	x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on(live, t6);
	x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = t23 & t24;
		if !any(&t23) { break; }
		x6 = x4_36 - x4_32;
		let mut t25 = [[0u8; 64]; 8];
		let t26 = words2(x4_0);
		let t27 = words2(x4_4);
		let t28 = words2(x4_8);
		let t29 = words2(x4_12);
		let t30 = words4(x4_16);
		let t31 = words2(x4_24);
		let t32 = words2(x4_28);
		let t33 = words2(x4_32);
		let t34 = words2(x4_36);
		let t35 = words2(x4_40);
		let t36 = words2(x4_44);
		let t37 = words2(x4_48);
		let t38 = words2(x4_52);
		let t39 = words2(x4_56);
		let t40 = words2(x4_60);
		for j in 0..8 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		let t41: R<2>;
		let t42 = bits(&t23);
		if t42.count_ones() <= 2 {
			let mut t43 = [0u32; 8];
			let mut t44 = t42;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t46 = i06218dd8127fbf70(l, lid0, splat(u32::MAX), t45);
				t43[j] = vgetq_lane_u32::<0>(t46[0]);
			}
			t41 = regs2(t43);
		} else {
			t41 = icead6929ba76b776(l, lid0, t23, t25.as_ptr() as *const u8, 0u32);
		}
		x7 = t41;
		let t47 = x6 + x7;
		let t48 = clt_r(x1, t47);
		let t49 = ix_on(t23, t0);
		let t50 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t49, 40);
		let t51 = splat(x5.wrapping_add(1u32));
		let t52 = ceq_r(t51, t50);
		let t53 = t48 | t52;
		let t54 = t23 & t53;
		if any(&t54) {
			let t55 = cge_r(x1, x6);
			(*x3) = bsl_r(t54, t55, *x3);
			let mut t56 = Z2;
			let t57 = t54 & (*x3);
			let t58 = t54 & !(*x3);
			if any(&t57) {
				let t59: R<2>;
				let t60 = bits(&t57);
				if t60.count_ones() <= 2 {
					let t61 = words4(x4_16);
					let mut t62 = [0u32; 8];
					let mut t63 = t60;
					while t63 != 0 {
						let j = t63.trailing_zeros() as usize;
						t63 &= t63 - 1;
						let t64 = splat64((((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8) as usize as u64);
						let t65 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), t64);
						t62[j] = vgetq_lane_u32::<0>(t65[0]);
					}
					t59 = regs2(t62);
				} else {
					t59 = ied1a1717c6a5b3c8(l, lid0, t57, x4_16);
				}
				let t66 = t59 + x1;
				let t67 = t66 - x6;
				let t68: R<4>;
				let t69 = bits(&t57);
				if t69.count_ones() <= 2 {
					let t70 = words4(x4_16);
					let t71 = words2(t67);
					let mut t72 = [0u32; 16];
					let mut t73 = t69;
					while t73 != 0 {
						let j = t73.trailing_zeros() as usize;
						t73 &= t73 - 1;
						let t74 = splat64((((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8) as usize as u64);
						let t75 = splat(t71[j]);
						let t76 = splat(1u32);
						let t77 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t74, t75, t76);
						t72[j] = vgetq_lane_u32::<0>(t77[0]);
						t72[8 + j] = vgetq_lane_u32::<0>(t77[2]);
					}
					t68 = regs4(t72);
				} else {
					let t78 = splat(1u32);
					t68 = ifae7371b4c1011fc(l, lid0, t57, x4_16, t67, t78);
				}
				let t79: R<2> = lo(t68);
				t56 = bsl_r(t57, t79, t56);
			}
			{
				let t80 = x4_32 + x1;
				t56 = bsl_r(t58, t80, t56);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t54, t56, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let mut t81 = [[0u8; 64]; 8];
			let t82 = words2(x4_0);
			let t83 = words2(x4_4);
			let t84 = words2(x4_8);
			let t85 = words2(x4_12);
			let t86 = words4(x4_16);
			let t87 = words2(x4_24);
			let t88 = words2(x4_28);
			let t89 = words2(x4_32);
			let t90 = words2(x4_36);
			let t91 = words2(x4_40);
			let t92 = words2(x4_44);
			let t93 = words2(x4_48);
			let t94 = words2(x4_52);
			let t95 = words2(x4_56);
			let t96 = words2(x4_60);
			for j in 0..8 { (t81[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t82[j]); (t81[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t83[j]); (t81[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t84[j]); (t81[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t85[j]); (t81[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8); (t81[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t87[j]); (t81[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t88[j]); (t81[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t89[j]); (t81[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t90[j]); (t81[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t91[j]); (t81[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t92[j]); (t81[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t93[j]); (t81[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t94[j]); (t81[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t95[j]); (t81[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t96[j]); }
			let t97 = words2(t54);
			for j in 0..8 { if t97[j] != 0 { res[j] = (((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = live & !t54;
		}
		let t98 = t23 & live;
		if any(&t98) {
			let t99 = x6 + x7;
			x1 = x1 - t99;
			let t100 = ix_on(t98, t0);
			let t101 = ld_u64(x0b as *const u8, t100, 40);
			let t102 = i4f33b62979af996e(l, lid0, t98, t101, x4_40);
			let t103 = ix_on(t98, t6);
			x4_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t103, 64);
			let t104 = ix_on(t98, t6);
			x4_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t104, 64);
			let t105 = ix_on(t98, t6);
			x4_8 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(8) as *const u8, t105, 64);
			let t106 = ix_on(t98, t6);
			x4_12 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(12) as *const u8, t106, 64);
			let t107 = ix_on(t98, t6);
			x4_16 = ld_u64((t102.as_ptr() as *const u8).wrapping_add(16) as *const u8, t107, 64);
			let t108 = addrs_w(x4_16, t98);
			let t109 = ix_on(t98, t6);
			x4_24 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(24) as *const u8, t109, 64);
			let t110 = ix_on(t98, t6);
			x4_28 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(28) as *const u8, t110, 64);
			let t111 = ix_on(t98, t6);
			x4_32 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(32) as *const u8, t111, 64);
			let t112 = ix_on(t98, t6);
			x4_36 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(36) as *const u8, t112, 64);
			let t113 = ix_on(t98, t6);
			x4_40 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(40) as *const u8, t113, 64);
			let t114 = ix_on(t98, t6);
			x4_44 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(44) as *const u8, t114, 64);
			let t115 = ix_on(t98, t6);
			x4_48 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(48) as *const u8, t115, 64);
			let t116 = ix_on(t98, t6);
			x4_52 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(52) as *const u8, t116, 64);
			let t117 = ix_on(t98, t6);
			x4_56 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(56) as *const u8, t117, 64);
			let t118 = ix_on(t98, t6);
			x4_60 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(60) as *const u8, t118, 64);
		}
		let t119 = t23 & live;
		let t120 = x5;
		x5 = x5.wrapping_add(1u32);
		t23 = t23 & live;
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

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i44c231b308580042(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i53c6808f93654530(l, lid0, t1, x0, t2);
	}
}

/// `cache_sizes`.
pub(super) unsafe fn i44f9fda16b6d830d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = [[0u8; 16]; 8];
	let mut live = k;
	let mut res = Z2;
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = Z2;
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r])));
	let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r])));
	let t9 = cat_w(t7, t8);
	let t10 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t9;
	let t11 = cat_w(lo(t10), hi(t10));
	res = ic8ea188255ca53f7(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `merge_sketch_inner`.
pub(super) unsafe fn i44fd90318f857125(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t30, t31);
	i207dba518fa931b4(l, lid0, t20.as_ptr() as *const u8, 0u32, x17, t32, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i45687c8a530cd5f2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `named_row`.
pub(super) unsafe fn i4649ef9e8ce9f34f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [[0u8; 12]; 8];
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 6] = [Z2; 6];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
	let t1 = splat(a0);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 12));
	let t4 = splat(a1);
	let t5 = words2(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 12));
	let t6 = splat(a2);
	let t7 = words2(t2);
	stj_u32(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 12));
	x5 = Z2;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t8 = ix_on(live, t2);
			let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 12);
			let t10 = splat(x8);
			let t11 = t9 + t10;
			let t12 = splat64(arg0 as usize as u64);
			let t13 = splat(a3 as u32);
			let t14 = i28a850379607b0aa(l, lid0, live, t12, t13, x2, t11);
			let t15 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t15] = bsl_w(live, t14, x7[t15]);
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = a4 as u32;
		let t18 = i3b79e3feafec6f37(l, lid0, live, arg0, t17, &mut x7, &mut x9);
		let t19 = live & t18;
		{
			let t20 = splat(1u32.wrapping_shl(x6 as u32));
			let t21 = x5 | t20;
			x5 = bsl_r(t19, t21, x5);
			let t22 = iota(x3i);
			let t23 = words2(t22);
			stj_u32(t19, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t23[j] as usize * 12));
		}
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `consolidate_segments_items_inner`.
pub(super) unsafe fn i469f2363a149deb9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i8a25f70f94ec4034(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `own_row`.
pub(super) unsafe fn i46eb0ab2f15af629(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z2; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z2;
		let t13 = ceq_r(t11, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t15, 64);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t17, 64);
				let t19 = clt_r(x3, t18);
				t16 = t16 & t19;
				if !any(&t16) { break; }
				let t20 = i8b1ac1b4cb1e788d(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21 = t16 & t20;
				{
					res = bsl_r(t21, x3, res);
					live = live & !t21;
				}
				let t22 = t16 & live;
				let t23 = splat(1u32);
				let t24 = x3 + t23;
				let t25 = x3;
				x3 = t24;
				t16 = t16 & live;
			}
			let t26 = t14 & live;
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = bsl_r(t26, t27, res);
				live = live & !t26;
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 64);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 64);
			let t32: R<2>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let t34 = words4(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = splat64((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as usize as u64);
					let t38 = splat(112u32);
					let t39 = i1c43e472eaa43ec5(l, lid0, splat(u32::MAX), t37, t38, 8u32);
					t35[j] = vgetq_lane_u32::<0>(t39[0]);
				}
				t32 = regs2(t35);
			} else {
				let t40 = splat(112u32);
				t32 = i1c43e472eaa43ec5(l, lid0, live, t31, t40, 8u32);
			}
			let t41: R<2> = lo(t32);
			x4 = t29 + cat_w(t41, Z2);
			let t42 = addrs_w(x4, live);
			let t43 = x4 + splat64(0u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t42[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t44[j] as *const u8) as *const u8);
			let t45 = x4 + splat64(4u64);
			let t46: [usize; 8] = core::array::from_fn(|j| t42[j].wrapping_add(4u64 as u64 as usize));
			let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
			let t48 = cne_r(t47, t12);
			let t49 = live & t48;
			if any(&t49) {
				let t50 = x4 + splat64(8u64);
				let t51: [usize; 8] = core::array::from_fn(|j| t42[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t51[j] as *const u8) as *const u8);
				x7 = id42bb18d0d495699(l, lid0, t49, x0b, x0i, x2, x6);
				let t52 = ix_on(t49, t0);
				x8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t52, 64);
				let t53 = ix_on(t49, t0);
				x9 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t53, 64);
				let mut t54 = t49;
				loop {
					let t55 = clt_r(x8, x9);
					t54 = t54 & t55;
					if !any(&t54) { break; }
					let t56 = x8 + x9;
					x10 = R(core::array::from_fn(|r| vshlq_u32(t56[r], vdupq_n_s32(-1))));
					let t57 = ice2d56291c481414(l, lid0, t54, x1b, x1i, x10, x6);
					let t58 = lt64s(t57, x7);
					let t59 = t54 & t58;
					{
						let t60 = splat(1u32);
						let t61 = x10 + t60;
						x8 = bsl_r(t59, t61, x8);
					}
					let t62 = t54 & !t58;
					{
						x9 = bsl_r(t62, x10, x9);
					}
				}
				let mut t63 = t49;
				loop {
					let t64 = ix_on(t63, t0);
					let t65 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t64, 64);
					let t66 = clt_r(x8, t65);
					let t67 = t63 & t66;
					let mut t68: R<2> = t66;
					if any(&t67) {
						let t69 = ice2d56291c481414(l, lid0, t67, x1b, x1i, x8, x6);
						let t70 = eq64(t69, x7);
						t68 = bsl_r(t67, t70, t68);
					}
					t63 = t63 & t68;
					if !any(&t63) { break; }
					let t71 = i8b1ac1b4cb1e788d(l, lid0, t63, x0b, x0i, x1b, x1i, x8, x2);
					let t72 = t63 & t71;
					{
						res = bsl_r(t72, x8, res);
						live = live & !t72;
					}
					let t73 = t63 & live;
					let t74 = splat(1u32);
					let t75 = x8 + t74;
					let t76 = x8;
					x8 = t75;
					t63 = t63 & live;
				}
				let t77 = t49 & live;
				if any(&t77) {
					let t78 = splat(4294967295u32);
					res = bsl_r(t77, t78, res);
					live = live & !t77;
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t79 = live;
				loop {
					let t80 = splat(x12);
					let t81 = clt_r(t80, x5);
					t79 = t79 & t81;
					if !any(&t79) { break; }
					let t82 = ix_on(t79, t0);
					let t83 = ld_u64(x1b as *const u8, t82, 64);
					let t84 = x4 + splat64(8u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t42[j].wrapping_add(8u64 as u64 as usize));
					let t86 = t84 + splat64(2u32.wrapping_mul(x12) as u64);
					let t87: [usize; 8] = core::array::from_fn(|j| t85[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t88 = ldj_u16(|j| (t87[j] as *const u8) as *const u8);
					let t89 = id42bb18d0d495699(l, lid0, t79, x0b, x0i, x2, t88);
					let t90: R<4>;
					let t91 = bits(&t79);
					if t91.count_ones() <= 2 {
						let t92 = words4(t83);
						let t93 = words4(x11);
						let t94 = words4(t89);
						let mut t95 = [0u32; 16];
						let mut t96 = t91;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = splat64((((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8) as usize as u64);
							let t98 = splat64((t93[8 + j] as u64) << 32 | t93[j] as u64);
							let t99 = splat64((t94[8 + j] as u64) << 32 | t94[j] as u64);
							let t100 = i06d6c318889a1118(l, lid0, splat(u32::MAX), t97, 0u64, t98, t99);
							t95[j] = vgetq_lane_u32::<0>(t100[0]);
							t95[8 + j] = vgetq_lane_u32::<0>(t100[2]);
						}
						t90 = regs4(t95);
					} else {
						t90 = i06d6c318889a1118(l, lid0, t79, t83, 0u64, x11, t89);
					}
					x11 = bsl_w(t79, t90, x11);
					let t101 = t79 & live;
					let t102 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t103 = ix_on(live, t0);
				let t104 = ld_u64(x1b as *const u8, t103, 64);
				let t105: R<4>;
				let t106 = bits(&live);
				if t106.count_ones() <= 2 {
					let t107 = words4(t104);
					let t108 = words4(x11);
					let mut t109 = [0u32; 16];
					let mut t110 = t106;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = splat64((((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8) as usize as u64);
						let t112 = splat64((t108[8 + j] as u64) << 32 | t108[j] as u64);
						let t113 = i37c083f6b0f441a1(l, lid0, splat(u32::MAX), t111, 0u64, t12, t112);
						t109[j] = vgetq_lane_u32::<0>(t113[0]);
						t109[8 + j] = vgetq_lane_u32::<0>(t113[2]);
					}
					t105 = regs4(t109);
				} else {
					t105 = i37c083f6b0f441a1(l, lid0, live, t104, 0u64, t12, x11);
				}
				x13 = t105;
				x14 = 0u32;
				let mut t114 = live;
				loop {
					let t115: R<2> = lo(x13);
					let t116 = splat(x14);
					let t117 = clt_r(t116, t115);
					t114 = t114 & t117;
					if !any(&t114) { break; }
					let t118 = ix_on(t114, t0);
					let t119 = ld_u64(x1b as *const u8, t118, 64);
					let t120 = shr64(x13, 32u64 as u32);
					let t121: R<2> = lo(t120);
					let t122 = splat(x14);
					let t123 = t121 + t122;
					let t124: R<2>;
					let t125 = bits(&t114);
					if t125.count_ones() <= 2 {
						let t126 = words4(t119);
						let t127 = words2(t123);
						let mut t128 = [0u32; 8];
						let mut t129 = t125;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = splat64((((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8) as usize as u64);
							let t131 = splat(t127[j]);
							let t132 = i404005bbc0bf0ff4(l, lid0, splat(u32::MAX), t130, 0u64, t12, t131);
							t128[j] = vgetq_lane_u32::<0>(t132[0]);
						}
						t124 = regs2(t128);
					} else {
						t124 = i404005bbc0bf0ff4(l, lid0, t114, t119, 0u64, t12, t123);
					}
					x15 = t124;
					let t133 = i8b1ac1b4cb1e788d(l, lid0, t114, x0b, x0i, x1b, x1i, x15, x2);
					let t134 = t114 & t133;
					{
						res = bsl_r(t134, x15, res);
						live = live & !t134;
					}
					let t135 = t114 & live;
					let t136 = x14;
					x14 = x14.wrapping_add(1u32);
					t114 = t114 & live;
				}
				if any(&live) {
					let t137 = splat(4294967295u32);
					res = bsl_r(live, t137, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `own_live`.
pub(super) unsafe fn i471356aeb534ed82(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i0a9ab2e131ad0601(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i4f33b62979af996e(l, lid0, t0, x0, x6);
		let t3 = i43e2d23726ae3b3d(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i47ee47e1a735a2b7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i48dd5569f14a654a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = x0 + x1;
		sta_u64(t7, t6, x2);
	}
	let t8 = live & !t5;
	{
		let t9 = bits(&t8);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words4(x1);
			let t12 = words4(x2);
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = splat64((((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8) as usize as u64);
				let t15 = splat64((t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t16 = splat64((t12[8 + j] as u64) << 32 | t12[j] as u64);
				i39c58cca52da2930(l, lid0, splat(u32::MAX), t14, t15, t16, 64u32);
			}
		} else {
			i39c58cca52da2930(l, lid0, t8, x0, x1, x2, 64u32);
		}
	}
}

/// `phase_digests`.
pub(super) unsafe fn i4900482e7aa47a82(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11] = [Z2; 3];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	x7 = i64061235876550ca(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t1 = splat(64u32);
		let t2 = x3 * t1;
		let t3 = splat(x9);
		let t4 = t2 + t3;
		let t5 = iota(x4);
		x10 = t4 + t5;
		let t6 = clt_r(x10, x7);
		let t7 = iota(x4.wrapping_add(x9));
		let t8 = clt_r(t7, t1);
		x11 = t8 & t6;
		x12 = t0;
		if any(&x11) {
			let t9 = iota(x1i);
			let t10 = ix_on(x11, t9);
			let t11 = ld_u64(x1b as *const u8, t10, 64);
			let t12 = ix_on(x11, t9);
			let t13 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t12, 64);
			let t14 = splat(4u32);
			let t15 = t14 * x10;
			let t16 = t13 + t15;
			let t17: R<2> = lo(t16);
			let t18 = t11 + cat_w(t17, Z2);
			let t19 = lda_u32(t18, x11);
			let t20 = iaa7fe858e8f59ab7(l, lid0, x11, x0b, x0i, t19);
			x12 = bsl_w(x11, t20, x12);
			let t21 = ix_on(x11, t9);
			let t22 = ld_u64(x1b as *const u8, t21, 64);
			let t23 = ix_on(x11, t9);
			let t24 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t23, 64);
			let t25 = t14 * x10;
			let t26 = t24 + t25;
			let t27: R<2> = lo(t26);
			let t28 = t22 + cat_w(t27, Z2);
			let t29 = lda_u32(t28, x11);
			let t30 = splat(1u32);
			let t31 = ceq_r(t29, t30);
			let mut t32 = Z4;
			let t33 = x11 & t31;
			let t34 = x11 & !t31;
			{
				t32 = bsl_w(t33, x12, t32);
			}
			{
				let t35 = splat64(0u64) - x12;
				t32 = bsl_w(t34, t35, t32);
			}
			x12 = bsl_w(x11, t32, x12);
		}
		let t36 = i24f7515e5b43807d(l, lid0, x12, x4, x5, arg8_x6);
		let t37 = iota(0u32);
		x13_0 = ld_u64((t36.as_ptr() as *const u8) as *const u8, t37, 16);
		x13_8 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(8) as *const u8, t37, 16);
		if any(&x11) {
			let t38 = x8 + x13_0;
			let t39 = iota(x2i);
			let t40 = ix_on(x11, t39);
			let t41 = ld_u64(x2b as *const u8, t40, 40);
			let t42 = ix_on(x11, t39);
			let t43 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = t44 * x10;
			let t46 = t43 + t45;
			let t47: R<2> = lo(t46);
			let t48 = t41 + cat_w(t47, Z2);
			sta_u64(t48, x11, t38);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t49 = iota(x4);
		let t50 = Z2;
		let t51 = ceq_r(t49, t50);
		let t52 = live & t51;
		if any(&t52) {
			let t53 = iota(x2i);
			let t54 = ix_on(t52, t53);
			let t55 = ld_u64(x2b as *const u8, t54, 40);
			let t56 = ix_on(t52, t53);
			let t57 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t56, 40);
			let t58 = splat(8u32);
			let t59 = t58 * x3;
			let t60 = t57 + t59;
			let t61: R<2> = lo(t60);
			let t62 = t55 + cat_w(t61, Z2);
			sta_u64(t62, t52, x8);
		}
	}
}

