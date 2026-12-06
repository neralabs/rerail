//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `state_end`.
pub(super) unsafe fn iea812f8f4555f470(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z2;
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6 = ic82fd22c545d7b01(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = bsl_r(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn ieae8c45a690e4b58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ieaf3068ae8c8da50(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i9395e7e2173d113e(l, lid0, live, x0, x1, x2);
	let t1 = i39ff1343f83aaf97(l, lid0, live, x0, t0);
	res = i5cc1bed2d3229447(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `rel_continue_far`.
pub(super) unsafe fn ieb6d1902bf2cca7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2 = splat(x4);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5 = x1 + t4;
	let t6 = splat(x2);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9 = x1 + t8;
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words2(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13 = x1 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17 = t15 | t16;
	let t18 = words2(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `shape_ix_key`.
pub(super) unsafe fn ieb7c7d5648b11926(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7 = t1 & live;
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wave_map_count_items_n`.
#[inline]
pub(super) unsafe fn iebb0bcbe308711b8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn iebf1c2cae663de62(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 32], x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = i4dbb53ddde76cbc0(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = ie5f3ce9780fefd3d(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = i1aa044c8afc2cada(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `fx_runs`.
#[inline]
pub(super) unsafe fn iec06a9e3618a3b3a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> *const u8 {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0: u32 = (a0.wrapping_add((a1.wrapping_add(x2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	res = if760e5411abc21d8(l, lid0, live, x0, t0);
	return res;
}

/// `own_get`.
pub(super) unsafe fn iec15ca239631ed5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		t0 = i835428fb8b5d800c(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
	} else {
		t0 = i2a7d88ba22bba310(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `k0_is_statement`.
pub(super) unsafe fn iec229073dafd6695(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let mut t0 = splat(if x1 != 0u32 { u32::MAX } else { 0 });
	if (((x1) != (0u32))) {
		let t1 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
		let t2 = Z2;
		t0 = ceq_r(t1, t2);
	}
	let mut t3: R<2> = t0;
	if any(&t0) {
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = ide0b91f5240ed81a(l, lid0, t0, x0, x1);
		}
		t3 = bsl_r(t0, t4, t3);
	}
	res = t3;
	return res;
}

/// `ch_stratum`.
pub(super) unsafe fn iec52126f3e375dfb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = id7d15ff9ae16096e(l, lid0, live, a1, a0, 0u32, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(1u32);
		let t8 = i6fd4fd02b9903dc0(l, lid0, t4, t5, t6, x2, t7);
		let t9: R<2> = lo(t8);
		t2 = bsl_r(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `ch_view_of`.
pub(super) unsafe fn iec951196566f6949(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < 7u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<4>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let t4 = words4(x0);
			let mut t5 = [0u32; 16];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8, x3);
				let t8: u64 = t7 as u64;
				t5[j] = t8 as u32;
				t5[8 + j] = (t8 >> 32) as u32;
			}
			t2 = regs4(t5);
		} else {
			t2 = i655228825d41843c(l, lid0, t0, x0, x3);
		}
		let t9 = ne64(t2, splat64(0i64 as u64));
		let t10 = t0 & t9;
		let mut t11: R<2> = t9;
		if any(&t10) {
			let t12: R<4>;
			let t13 = bits(&t10);
			if t13.count_ones() <= 2 {
				let t14 = words4(x0);
				let mut t15 = [0u32; 16];
				let mut t16 = t13;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, x3);
					let t18: u64 = t17 as u64;
					t15[j] = t18 as u32;
					t15[8 + j] = (t18 >> 32) as u32;
				}
				t12 = regs4(t15);
			} else {
				t12 = i655228825d41843c(l, lid0, t10, x0, x3);
			}
			let t19 = eq64(t12, x1);
			t11 = bsl_r(t10, t19, t11);
		}
		let t20 = t0 & t11;
		let mut t21: R<2> = t11;
		if any(&t20) {
			let t22: R<2>;
			let t23 = bits(&t20);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i513bcf6c9d7ca284(l, lid0, splat(u32::MAX), x3);
					t24[j] = t26;
				}
				t22 = regs2(t24);
			} else {
				let t27 = i513bcf6c9d7ca284(l, lid0, t20, x3);
				t22 = splat(t27);
			}
			let t28 = ceq_r(t22, x2);
			t21 = bsl_r(t20, t28, t21);
		}
		let t29 = t0 & t21;
		{
			let t30 = splat(x3);
			res = bsl_r(t29, t30, res);
			live = live & !t29;
		}
		let t31 = t0 & live;
		let t32 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t33 = splat(4294967295u32);
		res = bsl_r(live, t33, res);
		live = live & !live;
	}
	res
}

/// `sk_group_remove`.
pub(super) unsafe fn ieca7513007bb4746(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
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
				i1b0f77eef7da9636(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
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
		let t11 = i947fcedc5fa78b41(l, lid0, splat(u32::MAX), t8, t9, t5, t10);
		let t12: R<2> = lo(t11);
		let t13 = splat64(x1 as usize as u64);
		let t14 = splat(x2);
		let t15 = splat(x5);
		let t16 = i3aa1addf35b0e5d3(l, lid0, splat(u32::MAX), t13, t14, t12, t15);
		x13 = ia759442367c80db3(l, lid0, splat(u32::MAX), t16);
		let t17 = ice2ec0769c6f4f4a(l, lid0, splat(u32::MAX), x13);
		let t18 = i9d70ab63abee4082(l, lid0, splat(u32::MAX), x13);
		let t19: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t18[r])))));
		i5913919535e29cd7(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t17, t19);
		let t20 = id3920262b53e903a(l, lid0, splat(u32::MAX), x13);
		let t21 = i43d0fbee369d1fce(l, lid0, splat(u32::MAX), x13);
		let t22 = ib0878767ac240d2f(l, lid0, splat(u32::MAX), t20, t21);
		iaff159e42d515186(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t22);
		x12 = x12.wrapping_add(x7);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x12);
		let t25 = splat(x11);
		let t26 = clt_r(t24, t25);
		t23 = t23 & t26;
		if !any(&t23) { break; }
		let t27: R<4>;
		let t28 = bits(&t23);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 16];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t29[j] = vgetq_lane_u32::<0>(t31[0]);
				t29[8 + j] = vgetq_lane_u32::<0>(t31[2]);
			}
			t27 = regs4(t29);
		} else {
			let t32 = splat64(x3 as usize as u64);
			let t33 = splat(x4);
			let t34 = splat(1u32);
			t27 = i947fcedc5fa78b41(l, lid0, t23, t32, t33, t24, t34);
		}
		let t35: R<2> = lo(t27);
		let t36 = splat64(x1 as usize as u64);
		let t37 = splat(x2);
		let t38 = splat(x5);
		let t39 = i3aa1addf35b0e5d3(l, lid0, t23, t36, t37, t35, t38);
		let t40: R<4>;
		let t41 = bits(&t23);
		if t41.count_ones() <= 2 {
			let t42 = words4(t39);
			let mut t43 = [0u32; 16];
			let mut t44 = t41;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i82d5e9f9a24ae36f(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t40 = regs4(t43);
		} else {
			t40 = ia759442367c80db3(l, lid0, t23, t39);
		}
		x13 = t40;
		let t47: R<2>;
		let t48 = bits(&t23);
		if t48.count_ones() <= 2 {
			let t49 = words4(x13);
			let mut t50 = [0u32; 8];
			let mut t51 = t48;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = if13626cb31185d47(l, lid0, splat(u32::MAX), (t49[8 + j] as u64) << 32 | t49[j] as u64);
				t50[j] = t52;
			}
			t47 = regs2(t50);
		} else {
			t47 = ice2ec0769c6f4f4a(l, lid0, t23, x13);
		}
		let t53: R<2>;
		let t54 = bits(&t23);
		if t54.count_ones() <= 2 {
			let t55 = words4(x13);
			let mut t56 = [0u32; 8];
			let mut t57 = t54;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i64c2240d64edb36c(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64);
				t56[j] = t58 as u32;
			}
			t53 = regs2(t56);
		} else {
			t53 = i9d70ab63abee4082(l, lid0, t23, x13);
		}
		let t59: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t53[r])))));
		i5913919535e29cd7(l, lid0, t23, x0.wrapping_add(336usize), t47, t59);
		let t60: R<2>;
		let t61 = bits(&t23);
		if t61.count_ones() <= 2 {
			let t62 = words4(x13);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i9c95cad1ff42e2de(l, lid0, splat(u32::MAX), (t62[8 + j] as u64) << 32 | t62[j] as u64);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = id3920262b53e903a(l, lid0, t23, x13);
		}
		let t66: R<2>;
		let t67 = bits(&t23);
		if t67.count_ones() <= 2 {
			let t68 = words4(x13);
			let mut t69 = [0u32; 8];
			let mut t70 = t67;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i57e3d928ef3cb995(l, lid0, splat(u32::MAX), (t68[8 + j] as u64) << 32 | t68[j] as u64);
				t69[j] = t71;
			}
			t66 = regs2(t69);
		} else {
			t66 = i43d0fbee369d1fce(l, lid0, t23, x13);
		}
		let t72: R<2>;
		let t73 = bits(&t23);
		if t73.count_ones() <= 2 {
			let t74 = words2(t60);
			let t75 = words2(t66);
			let mut t76 = [0u32; 8];
			let mut t77 = t73;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = i1e17bc04b79df553(l, lid0, splat(u32::MAX), t74[j], t75[j]);
				t76[j] = t78;
			}
			t72 = regs2(t76);
		} else {
			t72 = ib0878767ac240d2f(l, lid0, t23, t60, t66);
		}
		iaff159e42d515186(l, lid0, t23, x0.wrapping_add(51536usize), t72);
		let t79 = t23 & live;
		x12 = x12.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t80 = iota(x6);
		let t81 = Z2;
		let t82 = ceq_r(t80, t81);
		let t83 = live & t82;
		{
			if any(&t83) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t84 = iota(x14);
			let t85 = splat(256u32);
			let t86 = clt_r(t84, t85);
			if !all(&t86) { break; }
			let t87 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t88 = vmovl_u8(vld1_u8(t87.add(0)));
			let t89: R<2> = R([vmovl_u16(vget_low_u16(t88)), vmovl_u16(vget_high_u16(t88))]);
			let t90 = splat(32u32);
			let t91 = cle_r(t89, t90);
			if any(&t91) {
				let t92 = i8023114378e37f59(l, lid0, t91, x0, t84);
				let t93 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t91) {
					stjf_u8(t92, |j| (t93 as *mut u8).add(j));
				} else {
					stj_u8(t91, t92, |j| (t93 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t94 = live;
		loop {
			let t95 = iota(x14);
			let t96 = splat(256u32);
			let t97 = clt_r(t95, t96);
			t94 = t94 & t97;
			if !any(&t94) { break; }
			let t98 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t99: R<2>;
			if all(&t94) {
				let t100 = vmovl_u8(vld1_u8(t98.add(0)));
				t99 = R([vmovl_u16(vget_low_u16(t100)), vmovl_u16(vget_high_u16(t100))]);
			} else {
				let t101 = ix_on(t94, t95);
				t99 = ld_u8(x0.wrapping_add(80usize) as *const u8, t101, 1);
			}
			let t102 = splat(32u32);
			let t103 = cle_r(t99, t102);
			let t104 = t94 & t103;
			if any(&t104) {
				let t105 = i8023114378e37f59(l, lid0, t104, x0, t95);
				let t106 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t104) {
					stjf_u8(t105, |j| (t106 as *mut u8).add(j));
				} else {
					stj_u8(t104, t105, |j| (t106 as *mut u8).add(j) as *mut u8);
				}
			}
			let t107 = t94 & live;
			x14 = x14.wrapping_add(x7);
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
}

/// `sk_remove`.
pub(super) unsafe fn iecb73811b23842af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x11, mut x12] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ia759442367c80db3(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = i43d0fbee369d1fce(l, lid0, live, x3);
	i1893de426340f050(l, lid0, live, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		iddc521a9279bb717(l, lid0, live, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			ifbf9035fa4b2c381(l, lid0, live, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = i69fb0dbee3ba0dd2(l, lid0, live, x0, x1, x2 as i64);
				let t2 = ne64(t1, splat64(0i64 as u64));
				let t3 = live & t2;
				{
					live = live & !t3;
				}
				if any(&live) {
					x6 = 0u32;
					loop {
						if !(x6 < 256u32) { break; }
						(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
						let t4 = x6;
						x6 = x6.wrapping_add(1u32);
					}
					x7 = 0u32;
					't5: loop {
						if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
						't6: {
							if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
								break 't6;
							}
							let t7: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
							x8 = i82d5e9f9a24ae36f(l, lid0, live, t7);
							x9 = i9c95cad1ff42e2de(l, lid0, live, x8);
							x10 = i57e3d928ef3cb995(l, lid0, live, x8);
							if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
								(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
							}
						}
						let t8 = x7;
						x7 = x7.wrapping_add(1u32);
					}
				}
			} else {
				x11 = ib0878767ac240d2f(l, lid0, live, x4, x5);
				let t9 = ix_on(live, x11);
				let t10 = x0.wrapping_add(51536usize) as *const u32;
				let mut t11 = Z2;
				let t12 = words2(t9);
				t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
				let t13 = splat(x2 as u32);
				let t14 = cgt_r(t11, t13);
				let mut t15 = Z2;
				let t16 = live & t14;
				let t17 = live & !t14;
				if any(&t16) {
					let t18 = ix_on(t16, x11);
					let t19 = x0.wrapping_add(51536usize) as *const u32;
					let mut t20 = Z2;
					let t21 = words2(t18);
					t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
					let t22 = splat(x2 as u32);
					let t23 = t20 - t22;
					t15 = bsl_r(t16, t23, t15);
				}
				{
					let t24 = Z2;
					t15 = bsl_r(t17, t24, t15);
				}
				let t25 = words2(x11);
				stj_u32(live, t15, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t25[j] as usize) as *mut u8);
				let t26 = splat(32u32);
				let t27 = clt_r(x5, t26);
				let mut t28 = Z2;
				let t29 = live & t27;
				let t30 = live & !t27;
				{
					t28 = bsl_r(t29, x5, t28);
				}
				{
					t28 = bsl_r(t30, t26, t28);
				}
				x12 = t28;
				let t31 = ix_on(live, x11);
				let t32 = x0.wrapping_add(51536usize) as *const u32;
				let mut t33 = Z2;
				let t34 = words2(t31);
				t33 = ldj_u32(|j| t32.add(t34[j] as usize) as *const u8);
				let t35 = Z2;
				let t36 = ceq_r(t33, t35);
				let t37 = live & t36;
				let mut t38: R<2> = t36;
				if any(&t37) {
					let t39 = ix_on(t37, x4);
					let t40 = ld_u8(x0.wrapping_add(80usize) as *const u8, t39, 1);
					let t41 = cge_r(x12, t40);
					t38 = bsl_r(t37, t41, t38);
				}
				let t42 = live & t38;
				if any(&t42) {
					let t43 = i8023114378e37f59(l, lid0, t42, x0, x4);
					let t44 = words2(x4);
					stj_u8(t42, t43, |j| (x0.wrapping_add(80usize) as *mut u8).add(t44[j] as usize * 1));
				}
			}
		}
	}
}

/// `wv_find`.
pub(super) unsafe fn iecc757e7ab72b37e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i64a1e83561cc780a(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = t0 & t1;
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x14;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12 = ceq_r(x16, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x16 - t16;
			let t18 = i318836612d023618(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x14, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x14 + t16;
				let t22 = splat(x13);
				x14 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `po_holds`.
pub(super) unsafe fn iecf991fe2200006d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let t0 = splat(x2);
	x5 = ic66b399178d7edb8(l, lid0, live, x0, x1b, x1i, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x5);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = splat(x2);
		let t5 = idd3e3dc8ca191012(l, lid0, t1, x0, x1b, x1i, t4, x4, &mut x6);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = eq64(x6, x3);
		let t9 = t7 & t8;
		let t10 = t1 & t9;
		{
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ied0335fec0661bcb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0, x1);
	}
}

/// `wv_flips`.
pub(super) unsafe fn ied04f71f6f6b3f29(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 120);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 120);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = i63a58c1a883b433a(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = i63a58c1a883b433a(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn ied1a1717c6a5b3c8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `text_same`.
pub(super) unsafe fn ied22f2968e15b4a9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i84e508317d5a7390(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t2 = i84e508317d5a7390(l, lid0, live, x1b, x1i);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t11 = i3f8c6069bb6b026a(l, lid0, t10);
				t8[j] = t11 as u32;
			}
			t6 = regs2(t8);
		} else {
			let t12 = iota(0u32);
			let t13: R<2> = R(core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(40))));
			let t14: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(40))));
			let t15 = cat_w(lo(t13), lo(t14));
			let t16 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t15;
			let t17 = cat_w(lo(t16), hi(t16));
			t6 = i91413789bfdefade(l, lid0, t4, t17);
		}
		x4 = t6;
		let t18: R<2>;
		let t19 = bits(&t4);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 8];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t23 = i3f8c6069bb6b026a(l, lid0, t22);
				t20[j] = t23 as u32;
			}
			t18 = regs2(t20);
		} else {
			let t24 = iota(0u32);
			let t25: R<2> = R(core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(40))));
			let t26: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(40))));
			let t27 = cat_w(lo(t25), lo(t26));
			let t28 = splat64((x3.as_mut_ptr() as *const u8) as usize as u64) + t27;
			let t29 = cat_w(lo(t28), hi(t28));
			t18 = i91413789bfdefade(l, lid0, t4, t29);
		}
		x5 = t18;
		let t30 = cne_r(x4, x5);
		let t31 = t4 & t30;
		{
			let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t31, t32, res);
			live = live & !t31;
		}
		let t33 = t4 & live;
		if any(&t33) {
			let t34 = splat(0i32 as u32);
			let t35: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t34[r]))));
			let t36 = t33 & t35;
			{
				let t37 = splat((-1i32) as u32);
				let t38 = ceq_r(x4, t37);
				res = bsl_r(t36, t38, res);
				live = live & !t36;
			}
		}
		let t39 = t4 & live;
		t4 = t4 & live;
	}
	res
}

/// `enc_join`.
pub(super) unsafe fn ied6c89ae0411a302(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let mut x4 = [[0u8; 88]; 8];
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8, mut x13] = [Z2; 4];
	let [mut x3, mut x9, mut x10, mut x11_0, mut x12_0, mut x11_8, mut x12_8] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t1, 192);
	let t2 = addrs_w(x3, live);
	let t3 = splat64(9223372036854775807i64 as u64);
	let t4 = iota(0u32);
	let t5 = words2(t4);
	stj_u64(live, t3, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 88));
	let t6 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t7 = words2(t4);
	stj_u64(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t7[j] as usize * 88));
	let t8 = ix_on(live, t4);
	let t9 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 88);
	let t10 = words2(t4);
	stj_u64(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 88));
	let t11 = i2cd832293d347ab1(l, lid0, live);
	let t12 = words2(live);
	for j in 0..8 { if t12[j] != 0 { core::ptr::copy(t11.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t13 = i49603c8a2b0ca8f2(l, lid0, live);
	let t14 = words2(live);
	for j in 0..8 { if t14[j] != 0 { core::ptr::copy(t13.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t15 = splat64(0u64);
	let t16 = words2(t4);
	stj_u64(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t16[j] as usize * 88));
	let t17 = Z2;
	let t18 = words2(t4);
	stj_u32(live, t17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t18[j] as usize * 88));
	let t19 = iota(x1i);
	let t20 = ix_on(live, t19);
	let t21 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t20, 32);
	let t22 = words2(t4);
	stj_u32(live, t21, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t22[j] as usize * 88));
	x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = ix_on(t23, t19);
		let t25 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t24, 32);
		let t26 = splat(x6.wrapping_mul(128u32));
		let t27 = clt_r(t26, t25);
		t23 = t23 & t27;
		if !any(&t23) { break; }
		let t28 = ix_on(t23, t19);
		let t29 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t28, 32);
		let t30 = ix_on(t23, t19);
		let t31 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t30, 32);
		let t32 = splat(x6);
		let t33 = t32 * t31;
		x7 = t29 + t33;
		let t34 = ix_on(t23, t19);
		let t35 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t34, 32);
		let t36 = splat(x6.wrapping_mul(128u32));
		let t37 = t35 - t36;
		let t38: R<2>;
		let t39 = bits(&t23);
		if t39.count_ones() <= 2 {
			let t40 = words2(t37);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 128u32, t40[j]);
				t41[j] = t43;
			}
			t38 = regs2(t41);
		} else {
			let t44 = splat(128u32);
			t38 = i3fbb7c903d16894b(l, lid0, t23, t44, t37);
		}
		x8 = t38;
		let t45: R<2> = lo(x7);
		let t46 = x3 + cat_w(t45, Z2);
		x9 = lda_u64(t46, t23);
		let t47 = splat(8u32);
		let t48 = x7 + t47;
		let t49: R<2> = lo(t48);
		let t50 = x3 + cat_w(t49, Z2);
		x10 = lda_u64(t50, t23);
		let t51 = splat(16u32);
		let t52 = x7 + t51;
		let t53: R<2> = lo(t52);
		let t54 = x3 + cat_w(t53, Z2);
		x11_0 = lda_u64(t54, t23);
		let t55 = splat(24u32);
		let t56 = x7 + t55;
		let t57: R<2> = lo(t56);
		let t58 = x3 + cat_w(t57, Z2);
		x11_8 = lda_u64(t58, t23);
		let t59 = splat(32u32);
		let t60 = x7 + t59;
		let t61: R<2> = lo(t60);
		let t62 = x3 + cat_w(t61, Z2);
		x12_0 = lda_u64(t62, t23);
		let t63 = splat(40u32);
		let t64 = x7 + t63;
		let t65: R<2> = lo(t64);
		let t66 = x3 + cat_w(t65, Z2);
		x12_8 = lda_u64(t66, t23);
		let t67 = splat(56u32);
		let t68 = x7 + t67;
		let t69: R<2> = lo(t68);
		let t70 = x3 + cat_w(t69, Z2);
		x13 = lda_u32(t70, t23);
		let t71 = ix_on(t23, t4);
		let t72 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t71, 88);
		let t73 = splat(48u32);
		let t74 = x7 + t73;
		let t75: R<2> = lo(t74);
		let t76 = x3 + cat_w(t75, Z2);
		sta_u64(t76, t23, t72);
		let t77 = ix_on(t23, t4);
		let t78 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t77, 88);
		let t79 = splat(60u32);
		let t80 = x7 + t79;
		let t81: R<2> = lo(t80);
		let t82 = x3 + cat_w(t81, Z2);
		sta_u32(t82, t23, t78);
		let t83 = ix_on(t23, t4);
		let t84 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t83, 88);
		let t85 = lt64s(x9, t84);
		let mut t86 = Z4;
		let t87 = t23 & t85;
		let t88 = t23 & !t85;
		{
			t86 = bsl_w(t87, x9, t86);
		}
		if any(&t88) {
			let t89 = ix_on(t88, t4);
			let t90 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t89, 88);
			t86 = bsl_w(t88, t90, t86);
		}
		let t91 = words2(t4);
		stj_u64(t23, t86, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 88));
		let t92 = ix_on(t23, t4);
		let t93 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t92, 88);
		let t94 = lt64s(t93, x10);
		let mut t95 = Z4;
		let t96 = t23 & t94;
		let t97 = t23 & !t94;
		{
			t95 = bsl_w(t96, x10, t95);
		}
		if any(&t97) {
			let t98 = ix_on(t97, t4);
			let t99 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t98, 88);
			t95 = bsl_w(t97, t99, t95);
		}
		let t100 = words2(t4);
		stj_u64(t23, t95, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t100[j] as usize * 88));
		let t101 = ix_on(t23, t4);
		let t102 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t101, 88);
		let t103 = lt64s(t102, x9);
		let mut t104 = Z4;
		let t105 = t23 & t103;
		let t106 = t23 & !t103;
		{
			t104 = bsl_w(t105, x9, t104);
		}
		if any(&t106) {
			let t107 = ix_on(t106, t4);
			let t108 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t107, 88);
			t104 = bsl_w(t106, t108, t104);
		}
		let t109 = words2(t4);
		stj_u64(t23, t104, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t109[j] as usize * 88));
		let mut t110 = [[0u8; 16]; 8];
		let t111 = words4(x11_0);
		let t112 = words4(x11_8);
		for j in 0..8 { (t110[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t111[8 + j] as u64) << 32 | t111[j] as u64); (t110[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t112[8 + j] as u64) << 32 | t112[j] as u64) as i64); }
		let t113 = ic51d0209ebfb40a8(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32, t110.as_ptr() as *const u8, 0u32);
		let t114 = words2(t23);
		for j in 0..8 { if t114[j] != 0 { core::ptr::copy(((t113.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let mut t115 = [[0u8; 16]; 8];
		let t116 = words4(x12_0);
		let t117 = words4(x12_8);
		for j in 0..8 { (t115[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t116[8 + j] as u64) << 32 | t116[j] as u64); (t115[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t117[8 + j] as u64) << 32 | t117[j] as u64) as i64); }
		let t118 = i8daf5d9a77f98485(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize), 0u32, t115.as_ptr() as *const u8, 0u32);
		let t119 = words2(t23);
		for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let t120 = ix_on(t23, t4);
		let t121 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t120, 88);
		let t122 = splat(65535u32);
		let t123 = x13 & t122;
		let t124 = t121 + t123;
		let t125 = words2(t4);
		stj_u32(t23, t124, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t125[j] as usize * 88));
		let t126 = ix_on(t23, t4);
		let t127 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t126, 88);
		let t128 = x10 - x9;
		let t129: R<2>;
		let t130 = bits(&t23);
		if t130.count_ones() <= 2 {
			let t131 = words4(t128);
			let mut t132 = [0u32; 8];
			let mut t133 = t130;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				let t134 = i5dff316fc1db7073(l, lid0, splat(u32::MAX), (t131[8 + j] as u64) << 32 | t131[j] as u64);
				t132[j] = t134;
			}
			t129 = regs2(t132);
		} else {
			t129 = i69949aa638a9c874(l, lid0, t23, t128);
		}
		let t135: R<2> = lo(x8);
		let t136: R<2> = lo(t129);
		let t137 = cat_w(t135, Z2) * cat_w(t136, Z2);
		let t138 = t127 + t137;
		let t139 = words2(t4);
		stj_u64(t23, t138, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t139[j] as usize * 88));
		let t140: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
		let t141 = cne_r(t140, t17);
		let t142 = x5 | t141;
		x5 = bsl_r(t23, t142, x5);
		let t143 = t23 & live;
		let t144 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t145 = ix_on(live, t19);
	let t146 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t145, 32);
	let t147 = ceq_r(t146, t17);
	let mut t148 = Z4;
	let t149 = live & t147;
	let t150 = live & !t147;
	{
		let t151 = splat64(0i64 as u64);
		t148 = bsl_w(t149, t151, t148);
	}
	if any(&t150) {
		let t152 = i07efd32e0ead7505(l, lid0, t150, x0b, x0i, x1b, x1i, t17);
		t148 = bsl_w(t150, t152, t148);
	}
	let t153 = words2(t4);
	stj_u64(live, t148, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t153[j] as usize * 88));
	let t154 = ix_on(live, t19);
	let t155 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t154, 32);
	let t156 = ceq_r(t155, t17);
	let mut t157 = Z4;
	let t158 = live & t156;
	let t159 = live & !t156;
	{
		let t160 = splat64(0i64 as u64);
		t157 = bsl_w(t158, t160, t157);
	}
	if any(&t159) {
		let t161 = ix_on(t159, t4);
		let t162 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t161, 88);
		let t163 = ix_on(t159, t19);
		let t164 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t163, 32);
		let t165 = splat(1u32);
		let t166 = t164 - t165;
		let t167 = i07efd32e0ead7505(l, lid0, t159, x0b, x0i, x1b, x1i, t166);
		let t168 = ix_on(t159, t19);
		let t169 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t168, 32);
		let t170: R<4>;
		let t171 = bits(&t159);
		if t171.count_ones() <= 2 {
			let t172 = words4(t162);
			let t173 = words4(t167);
			let t174 = words2(t169);
			let mut t175 = [0u32; 16];
			let mut t176 = t171;
			while t176 != 0 {
				let j = t176.trailing_zeros() as usize;
				t176 &= t176 - 1;
				let t177 = ibd7d757c3beef502(l, lid0, splat(u32::MAX), ((t172[8 + j] as u64) << 32 | t172[j] as u64) as i64, ((t173[8 + j] as u64) << 32 | t173[j] as u64) as i64, t174[j]);
				let t178: u64 = t177 as u64;
				t175[j] = t178 as u32;
				t175[8 + j] = (t178 >> 32) as u32;
			}
			t170 = regs4(t175);
		} else {
			t170 = ib8bc61976d86f639(l, lid0, t159, t162, t167, t169);
		}
		t157 = bsl_w(t159, t170, t157);
	}
	let t179 = words2(t4);
	stj_u64(live, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t179[j] as usize * 88));
	let t180 = ix_on(live, t4);
	let t181 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t180, 88);
	let t182: R<2> = lo(x2);
	let t183 = x3 + cat_w(t182, Z2);
	sta_u64(t183, live, t181);
	let t184 = ix_on(live, t4);
	let t185 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t184, 88);
	let t186 = splat(8u32);
	let t187 = x2 + t186;
	let t188: R<2> = lo(t187);
	let t189 = x3 + cat_w(t188, Z2);
	sta_u64(t189, live, t185);
	let t190 = ix_on(live, t4);
	let t191 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t190, 88);
	let t192 = splat(16u32);
	let t193 = x2 + t192;
	let t194: R<2> = lo(t193);
	let t195 = x3 + cat_w(t194, Z2);
	sta_u64(t195, live, t191);
	let t196 = ix_on(live, t4);
	let t197 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t196, 88);
	let t198 = splat(24u32);
	let t199 = x2 + t198;
	let t200: R<2> = lo(t199);
	let t201 = x3 + cat_w(t200, Z2);
	sta_u64(t201, live, t197);
	let t202 = ix_on(live, t4);
	let t203 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t202, 88);
	let t204 = splat(32u32);
	let t205 = x2 + t204;
	let t206: R<2> = lo(t205);
	let t207 = x3 + cat_w(t206, Z2);
	sta_u64(t207, live, t203);
	let t208 = ix_on(live, t4);
	let t209 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize).wrapping_add(8u64 as usize) as *const u8, t208, 88);
	let t210 = splat(40u32);
	let t211 = x2 + t210;
	let t212: R<2> = lo(t211);
	let t213 = x3 + cat_w(t212, Z2);
	sta_u64(t213, live, t209);
	let t214 = ix_on(live, t4);
	let t215 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t214, 88);
	let t216 = splat(48u32);
	let t217 = x2 + t216;
	let t218: R<2> = lo(t217);
	let t219 = x3 + cat_w(t218, Z2);
	sta_u64(t219, live, t215);
	let t220 = ix_on(live, t4);
	let t221 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t220, 88);
	let t222 = splat(56u32);
	let t223 = x2 + t222;
	let t224: R<2> = lo(t223);
	let t225 = x3 + cat_w(t224, Z2);
	sta_u32(t225, live, t221);
	let t226 = ix_on(live, t4);
	let t227 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *const u8, t226, 88);
	let t228 = splat(60u32);
	let t229 = x2 + t228;
	let t230: R<2> = lo(t229);
	let t231 = x3 + cat_w(t230, Z2);
	sta_u32(t231, live, t227);
	let t232 = ix_on(live, t4);
	let t233 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 88);
	let t234 = splat(64u32);
	let t235 = x2 + t234;
	let t236: R<2> = lo(t235);
	let t237 = x3 + cat_w(t236, Z2);
	sta_u64(t237, live, t233);
	let t238 = ix_on(live, t4);
	let t239 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t238, 88);
	let t240 = splat(72u32);
	let t241 = x2 + t240;
	let t242: R<2> = lo(t241);
	let t243 = x3 + cat_w(t242, Z2);
	sta_u64(t243, live, t239);
	let t244 = ix_on(live, t4);
	let t245 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 88);
	let t246 = splat(80u32);
	let t247 = x2 + t246;
	let t248: R<2> = lo(t247);
	let t249 = x3 + cat_w(t248, Z2);
	sta_u64(t249, live, t245);
	let mut t250 = Z2;
	let t251 = live & x5;
	let t252 = live & !x5;
	{
		let t253 = splat(1u32);
		t250 = bsl_r(t251, t253, t250);
	}
	{
		t250 = bsl_r(t252, t17, t250);
	}
	let t254 = splat(88u32);
	let t255 = x2 + t254;
	let t256: R<2> = lo(t255);
	let t257 = x3 + cat_w(t256, Z2);
	sta_u32(t257, live, t250);
}

/// `consolidate_xpasses_again_inner`.
pub(super) unsafe fn ied7218506a40312a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = iced739c792b8e4de(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ie4f9c64b44fae902(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie4f9c64b44fae902(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `i128_min`.
#[inline]
pub(super) unsafe fn ied962f397d2749ce(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = ie170413c5df42389(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = i9725f55a1aebd758(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `probe_below`.
#[inline]
pub(super) unsafe fn iedbef6da3baed7aa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(184u64 as usize) as *mut u8).add(t1[j] as usize * 200));
	let t2 = words2(t0);
	stj_u64(live, x2, |j| (x0b.wrapping_add(192u64 as usize) as *mut u8).add(t2[j] as usize * 200));
}

/// `phase_ixopen`.
pub(super) unsafe fn iedc95c3f66dd6381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, arg5: *const u8) {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(220usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(228usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x1, x3);
				t5[j] = t7;
			}
			t3 = regs2(t5);
		} else {
			let t8 = i7742afe5b101574c(l, lid0, t0, x0, x1, x3);
			t3 = splat(t8);
		}
		x4 = t3;
		x5 = (x1.wrapping_add(16usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t9 = Z2;
		let t10 = x4 + t9;
		let t11 = splat(x5);
		let t12 = words2(t10);
		stj_u32(t0, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		x6 = 0u32;
		loop {
			if !(x6 < x5) { break; }
			let t13 = splat(((x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16) as u32);
			let t14 = words2(x4);
			stj_u16(t0, t13, |j| (x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u8).add(t14[j] as usize * 1));
			let t15 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if ((x3) >= (a1)) {
			x7 = (x1.wrapping_add(36usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t16: u32;
			if ((((x7) & (2u32))) != (0u32)) {
				t16 = a2.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			} else {
				t16 = 0u32;
			}
			x8 = t16;
			let t17: u32;
			if ((((x7) & (4u32))) != (0u32)) {
				t17 = a2;
			} else {
				t17 = 0u32;
			}
			x9 = t17;
			x10 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 4u32.wrapping_mul(a2), 8u32);
			x11 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 8u32.wrapping_mul(x8), 8u32);
			x12 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, x9, 8u32);
			let t18 = splat(4294967295u32);
			let t19 = ceq_r(x10, t18);
			let t20 = ceq_r(x11, t18);
			let t21 = t19 | t20;
			let t22 = ceq_r(x12, t18);
			let t23 = t21 | t22;
			let t24 = t0 & t23;
			{
				live = live & !t24;
			}
			let t25: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
			if any(&t25) {
				let t26 = splat(4u32);
				let t27 = x4 + t26;
				let t28 = splat(2u32);
				let t29 = words2(t27);
				stj_u32(t25, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
				let t30 = splat(40u32);
				let t31 = x4 + t30;
				let t32 = bits(&t25);
				if t32.count_ones() <= 2 {
					let t33 = words2(t31);
					let t34 = words2(x10);
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], a2, 4u32);
					}
				} else {
					let t36 = splat(a2);
					i56bee6919b727b41(l, lid0, t25, x0, t31, x10, t36, 4u32);
				}
				let t37 = splat(56u32);
				let t38 = x4 + t37;
				let t39 = bits(&t25);
				if t39.count_ones() <= 2 {
					let t40 = words2(t38);
					let t41 = words2(x11);
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t40[j], t41[j], x8, 8u32);
					}
				} else {
					let t43 = splat(x8);
					i56bee6919b727b41(l, lid0, t25, x0, t38, x11, t43, 8u32);
				}
				let t44 = splat(72u32);
				let t45 = x4 + t44;
				let t46 = bits(&t25);
				if t46.count_ones() <= 2 {
					let t47 = words2(t45);
					let t48 = words2(x12);
					let mut t49 = t46;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t47[j], t48[j], x9, 1u32);
					}
				} else {
					let t50 = splat(x9);
					i56bee6919b727b41(l, lid0, t25, x0, t45, x12, t50, 1u32);
				}
				t2 = t2 | t25;
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t51) {
			let mut t52: bool = x5 == 1u32;
			if t52 {
				t52 = (x0.wrapping_add((a3.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t53: bool = t52;
			if t53 {
				t53 = ((x0.wrapping_add((a3 as u64) as usize).wrapping_add(16usize) as *const u16).read_unaligned() as u32) == (x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			}
			if t53 {
				let t54 = splat(4u32);
				let t55 = x4 + t54;
				let t56 = splat(1u32);
				let t57 = words2(t55);
				stj_u32(t51, t56, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
				t2 = t2 | t51;
			}
			let t58: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
			if any(&t58) {
				x13 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 4u32.wrapping_mul(a4.wrapping_add(1u32)), 8u32);
				let t59: u32;
				if ((a2) > (1u32)) {
					t59 = a2;
				} else {
					t59 = 1u32;
				}
				x14 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 8u32.wrapping_mul(t59), 8u32);
				let t60 = splat(4294967295u32);
				let t61 = ceq_r(x13, t60);
				let t62 = ceq_r(x14, t60);
				let t63 = t61 | t62;
				let t64 = t51 & t63;
				{
					live = live & !t64;
				}
				let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
				if any(&t65) {
					let t66 = splat(24u32);
					let t67 = x4 + t66;
					let t68 = splat64(a4.wrapping_sub(1u32) as u64);
					let t69 = words2(t67);
					stj_u64(t65, t68, |j| (x0 as *mut u8).add(t69[j] as usize * 1));
					let t70 = splat(32u32);
					let t71 = x4 + t70;
					let t72 = bits(&t65);
					if t72.count_ones() <= 2 {
						let t73 = words2(t71);
						let t74 = words2(x13);
						let mut t75 = t72;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t73[j], t74[j], a4.wrapping_add(1u32), 4u32);
						}
					} else {
						let t76 = splat(a4.wrapping_add(1u32));
						i56bee6919b727b41(l, lid0, t65, x0, t71, x13, t76, 4u32);
					}
					let t77 = splat(40u32);
					let t78 = x4 + t77;
					let t79 = bits(&t65);
					if t79.count_ones() <= 2 {
						let t80 = words2(t78);
						let t81 = words2(x14);
						let mut t82 = t79;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t80[j], t81[j], a2, 4u32);
						}
					} else {
						let t83 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t78, x14, t83, 4u32);
					}
					let t84 = splat(48u32);
					let t85 = x4 + t84;
					let t86 = splat(4u32.wrapping_mul(a2));
					let t87 = x14 + t86;
					let t88 = bits(&t65);
					if t88.count_ones() <= 2 {
						let t89 = words2(t85);
						let t90 = words2(t87);
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t89[j], t90[j], a2, 4u32);
						}
					} else {
						let t92 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t85, t87, t92, 4u32);
					}
				}
			}
		}
		let t93 = t0 & live;
		let t94 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `enc_stats`.
pub(super) unsafe fn iedf2deec86078285(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = words4(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5 = x1 + t4;
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = words4(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11 = x1 + t10;
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = words4(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[8 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17 = x1 + t16;
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = words4(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23 = x1 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = words4(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[8 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29 = x1 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = words4(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35 = x1 + t34;
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = words4(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[8 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41 = x1 + t40;
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(words2(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46 = x1 + t45;
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(words2(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51 = x1 + t50;
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = words4(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57 = x1 + t56;
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = words4(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63 = x1 + t62;
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = words4(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `consolidate_enc_items_n`.
pub(super) unsafe fn iee4efeacb91cc54e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn iee58707c3c356a0e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `wv_px_code`.
pub(super) unsafe fn iee72b981b358870e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifc2dc792248371e5(l, lid0, live, x0, x3);
	x5 = ice037572c33bfb1c(l, lid0, live, x0, t0, x4);
	x6 = if0a5a4c89b79c623(l, lid0, live, x0, x5);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, x6);
	let mut t2: bool = t1;
	if !t2 {
		let t3 = ifb066e14d7cc12e7(l, lid0, live, x0, x5);
		t2 = t3 != 255u32;
	}
	let mut t4: bool = t2;
	if !t4 {
		t4 = x6 == 7u32;
	}
	let mut t5: bool = t4;
	if !t5 {
		t5 = x6 == 5u32;
	}
	let mut t6: bool = t5;
	if !t6 {
		let t7 = i0f1bf1c1546fc93c(l, lid0, live, x0, x5);
		t6 = t7 == 2u32;
	}
	if t6 {
		res = Z2;
		return res;
	}
	let t8 = i363b06b5ed58c25c(l, lid0, live, x0, x5);
	x7 = i2b9699e1792e407b(l, lid0, live, x1, t8);
	let t9 = splat(4294967295u32);
	let t10 = ceq_r(x7, t9);
	let t11 = live & t10;
	{
		let t12 = Z2;
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words2(x7);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t15[j], 4u32);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat64(x1 as usize as u64);
			t13 = iac98e9ce7091c25a(l, lid0, live, t19, x7, 4u32);
		}
		x8 = t13;
		let t20 = ceq_r(x8, t9);
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
		let t22 = splat(x2);
		let t23 = cne_r(t21, t22);
		let t24 = t20 | t23;
		let t25 = live & !t24;
		let mut t26: R<2> = t24;
		if any(&t25) {
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let t29 = words2(x8);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x1, t29[j]);
					t30[j] = if t32 { u32::MAX } else { 0 };
				}
				t27 = regs2(t30);
			} else {
				let t33 = splat64(x1 as usize as u64);
				t27 = i8012ae76150c141c(l, lid0, t25, t33, x8);
			}
			let t34 = !t27;
			t26 = bsl_r(t25, t34, t26);
		}
		let t35 = live & t26;
		{
			let t36 = Z2;
			res = bsl_r(t35, t36, res);
			live = live & !t35;
		}
		if any(&live) {
			let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
			let t38: R<2>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), x0, x5);
					t40[j] = vgetq_lane_u32::<0>(t42[0]);
				}
				t38 = regs2(t40);
			} else {
				t38 = i5c98f649f3f9f57b(l, lid0, live, x0, x5);
			}
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t44 = t37 | t43;
			let t45 = splat(1u32);
			let t46 = t44 + t45;
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `consolidate_passes_items_n`.
pub(super) unsafe fn ief1e61236c7f4f8c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn ief2b4e7ccdccb784(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if93f6224e6e134eb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if93f6224e6e134eb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_col_at`.
pub(super) unsafe fn ief37e0268e2e6fe0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i99da79998611ed9f(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ief3ff78d03e8ad29(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i75e24929c3064415(l, lid0, live, x0, x1, x2);
	let t1 = i88b2b371ef6be234(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `own_live`.
pub(super) unsafe fn ief4f91ae39486cbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i3ce62223eb65716c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ic82fd22c545d7b01(l, lid0, t4, x0, x6);
			let t7 = i6462ef23ed64044e(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `clif_f16_end`.
pub(super) unsafe fn ief8c10e3a5df0f8b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id421588afdbe737e(l, lid0, live, x0, x1, x2);
	let t0 = ia56642b7aee7f135(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn iefa17ee6a8d06f1b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn iefdfa3e4002db36a(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 37], x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = id1dbede974a4d20d(l, lid0, live, t3, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<4>; 32])), x1);
	let t4 = (*x0)[1];
	x2_12 = i2489744f284de942(l, lid0, live, t4, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<4>; 32])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = words4(x2_0);
	let t7 = words2(x2_8);
	let t8 = words2(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wv_writes`.
pub(super) unsafe fn ieff45cb2eb5b3c2b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x0, t0);
	let t2 = splat(4294967294u32);
	let t3 = cne_r(x0, t2);
	let t4 = t1 & t3;
	let t5 = splat(4294967293u32);
	let t6 = cne_r(x0, t5);
	let t7 = t4 & t6;
	let t8 = splat(4294967292u32);
	let t9 = cne_r(x0, t8);
	res = t7 & t9;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn if01c0561c98fa0d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
	res = i82fb0a6a0a57f8c2(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `wv_of_stratum`.
pub(super) unsafe fn if025995964fe273d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0: bool = x3 == 4294967295u32;
	if !t0 {
		let t1 = i62155d9512bf46fa(l, lid0, live, x0, x2);
		t0 = (x0.wrapping_add((t1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == x3;
	}
	res = t0;
	return res;
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn if03b506574829c4e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> [u8; 120] {
	let mut live = k;
	let mut res: [u8; 120] = [0u8; 120];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z2;
	let t5 = i11b64f7c5f571f7b(l, lid0, live, t0, t1, x2, t2, x4, x5, t3, t3, t4, t4, t4, t3);
	res = (t5.as_ptr() as *const [u8; 120]).read_unaligned();
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn if06aaa78f10bec1e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = i11ada322d8ad9d5c(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i11ada322d8ad9d5c(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = t0 & t7;
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = live & !t8;
		}
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `ch_perm`.
pub(super) unsafe fn if076ab38a54b64c7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = clt_r(x0, t0);
	let t2 = x1 & t1;
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1u32);
		let t7 = t6 - x0;
		t3 = bsl_r(t4, t7, t3);
	}
	{
		t3 = bsl_r(t5, x0, t3);
	}
	res = t3;
	return res;
}

/// `wv_xv`.
pub(super) unsafe fn if085262264d289b7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = ia1359a0fdae0f49b(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<2> = lo(x3);
	let t5 = t3 + cat_w(t4, Z2);
	let t6 = lda_u32(t5, live);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	let t9 = live & t8;
	if any(&t9) {
		let t10 = ix_on(t9, t1);
		let t11 = ld_u64(x0b as *const u8, t10, 120);
		let t12 = ix_on(t9, t1);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t9, t1);
		let t15 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t14, 120);
		let t16 = ix_on(t9, t1);
		let t17 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t16, 120);
		let t18 = ix_on(t9, t1);
		let t19 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t18, 120);
		let t20: R<2>;
		let t21 = bits(&t9);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i4a4c198a407b641c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t20 = regs2(t22);
		} else {
			t20 = i6e86329bec2987ea(l, lid0, t9, x0b, x0i, x2);
		}
		let t25 = ia67d20369d5c0b98(l, lid0, t9, t11, t13, t15, t17, t19, t20);
		res = bsl_w(t9, t25, res);
		live = live & !t9;
	}
	if any(&live) {
		let t26 = iaf9f849a62aed2ab(l, lid0, live, x0b, x0i, x3);
		res = bsl_w(live, t26, res);
		live = live & !live;
	}
	res
}

/// `wave_semi_count_inner`.
pub(super) unsafe fn if090c0ca4e1304b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(t11 as usize as u64);
		x13 = i151db7dcab8071b9(l, lid0, live, x11, t12, x12, t0, (arg2 as *const u32).read_unaligned(), 3u32);
		let t13 = splat(4294967295u32);
		let t14 = ceq_r(x13, t13);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = ibd9704073a446717(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t18);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i8700c9ebcfdf0220(l, lid0, live, arg0, x11, t20, t21, t22, t23, t19.as_ptr(), x12, x10, x13, 3u32);
			let t24 = splat(805306368u32);
			let t25 = t24 | x15;
			let t26 = splat64(x12 as usize as u64);
			let t27 = splat(3u32);
			let t28 = i3440cf059c1b5924(l, lid0, live, t26, t0, t27);
			let t29 = words2(t28);
			stj_u32(live, t25, |j| (x12 as *mut u8).add(t29[j] as usize * 1));
		}
	}
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `st_op`.
#[inline]
pub(super) unsafe fn if0a5a4c89b79c623(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_entries`.
pub(super) unsafe fn if0d8b5b59f0be40f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `seq_line`.
pub(super) unsafe fn if0f246f94cd13376(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 192);
	let t3 = clt_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 192);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 192);
		let t12 = t9 + t11;
		let t13 = clt_r(x1, t12);
		let mut t14 = Z2;
		let t15 = t6 & t13;
		let t16 = t6 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(2u32);
			t14 = bsl_r(t16, t18, t14);
		}
		t4 = bsl_r(t6, t14, t4);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 192);
	let t21 = clt_r(x1, t20);
	let mut t22 = Z2;
	let t23 = live & t21;
	let t24 = live & !t21;
	{
		let t25 = Z2;
		t22 = bsl_r(t23, t25, t22);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 192);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 192);
		let t30 = t27 + t29;
		let t31 = clt_r(x1, t30);
		let mut t32 = Z2;
		let t33 = t24 & t31;
		let t34 = t24 & !t31;
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 192);
			let t37 = x1 - t36;
			t32 = bsl_r(t33, t37, t32);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 192);
			let t40 = x1 - t39;
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 192);
			let t43 = t40 - t42;
			t32 = bsl_r(t34, t43, t32);
		}
		t22 = bsl_r(t24, t32, t22);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 192);
	let t46 = splat(2u32);
	let t47 = ceq_r(t45, t46);
	let mut t48 = Z2;
	let t49 = live & t47;
	let t50 = live & !t47;
	{
		let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((12u32 & 31) as i32))));
		t48 = bsl_r(t49, t51, t48);
	}
	{
		let t52 = Z2;
		t48 = bsl_r(t50, t52, t48);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 192);
	let t55 = ceq_r(t54, t46);
	let mut t56 = Z2;
	let t57 = live & t55;
	let t58 = live & !t55;
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 192);
		let t61 = t60 - x4_16;
		let t62: R<2>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = words2(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = regs2(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i3fbb7c903d16894b(l, lid0, t57, t68, t61);
		}
		t56 = bsl_r(t57, t62, t56);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 192);
		t56 = bsl_r(t58, t70, t56);
	}
	x4_20 = t56;
	let t71: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4_16[r], vdupq_n_s32(-7))));
	x4_24 = i4bda9d76e9432d3a(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = words2(x4_0);
	let t74 = words2(x4_4);
	let t75 = words2(x4_8);
	let t76 = words2(x4_12);
	let t77 = words2(x4_16);
	let t78 = words2(x4_20);
	let t79 = words2(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `wv_end`.
pub(super) unsafe fn if13544873f84bf1e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = i72803df6c5acb82f(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = i57573a10148c7564(l, lid0, live, t6, x7);
	let t8 = i9bf1d2051ef4eca5(l, lid0, live, t7);
	let t9 = !t8;
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = i57573a10148c7564(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20 = ceq_r(t12, t19);
		let t21 = live & t20;
		{
			let t22 = splat(4294967294u32);
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<2>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = words2(x6);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = regs2(t27);
			} else {
				t24 = i5ea6efd146c1e7fe(l, lid0, live, x0, x6);
			}
			let t30 = ceq_r(t24, t1);
			let t31 = live & t30;
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = words2(x6);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = regs2(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i3235ebf0dfd9f4aa(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40 = t32 + t39;
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = bsl_r(t31, t42, x8);
			}
			let t43 = live & !t30;
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x7);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = id903ea0259d66032(l, lid0, t43, t50, x7);
				}
				let t51: R<2>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = words2(t44);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1a46d011370c78c3(l, lid0, t43, t57, t44);
				}
				x9 = bsl_r(t43, t51, x9);
				let t58 = ceq_r(x9, t23);
				let t59 = t43 & !t58;
				let mut t60: R<2> = t58;
				if any(&t59) {
					let t61: R<2>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = words2(x9);
						let mut t64 = [0u32; 8];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = regs2(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = iac98e9ce7091c25a(l, lid0, t59, t67, x9, 4u32);
					}
					let t68 = ceq_r(t61, t23);
					t60 = bsl_r(t59, t68, t60);
				}
				let t69 = t43 & t60;
				{
					let t70 = splat(4294967293u32);
					res = bsl_r(t69, t70, res);
					live = live & !t69;
				}
				let t71 = t43 & live;
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = words2(x9);
						let mut t75 = [0u32; 8];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = regs2(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = iac98e9ce7091c25a(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = bsl_r(t71, t72, x8);
				}
			}
			if any(&live) {
				let t79 = ceq_r(x8, t23);
				let t80: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
				let t81 = splat(x5);
				let t82 = cne_r(t80, t81);
				let t83 = t79 | t82;
				let t84 = live & t83;
				{
					res = bsl_r(t84, t23, res);
					live = live & !t84;
				}
				if any(&live) {
					let t85 = cne_r(x9, t23);
					let t86 = live & t85;
					let mut t87: R<2> = t85;
					if any(&t86) {
						let t88: R<2>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = words2(x7);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = regs2(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ib20786128e90e4c4(l, lid0, t86, t94, x7);
						}
						t87 = bsl_r(t86, t88, t87);
					}
					let t95 = live & t87;
					if any(&t95) {
						let t96: R<2>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = words2(x9);
							let mut t99 = [0u32; 8];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = regs2(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = iac98e9ce7091c25a(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103 = ceq_r(x10, t23);
						let mut t104 = Z2;
						let t105 = t95 & t103;
						let t106 = t95 & !t103;
						{
							t104 = bsl_r(t105, t23, t104);
						}
						if any(&t106) {
							let t107: R<2>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = words2(x10);
								let mut t110 = [0u32; 8];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = regs2(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = iac98e9ce7091c25a(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = bsl_r(t106, t107, t104);
						}
						x11 = t104;
						let t114 = ceq_r(x11, t23);
						let t115: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vdupq_n_s32(-3))));
						let t116 = splat(x5);
						let t117 = cne_r(t115, t116);
						let t118 = t114 | t117;
						let t119 = t95 & t118;
						{
							let t120 = splat(4294967292u32);
							res = bsl_r(t119, t120, res);
							live = live & !t119;
						}
					}
					if any(&live) {
						let t121: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
						res = bsl_r(live, t121, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn if13626cb31185d47(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `text_in`.
pub(super) unsafe fn if138a9e8bc7a086d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> [[u8; 24]; 8] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x3_0 = 0usize as *const u8;
	let t0 = Z2;
	x3_8 = t0;
	x3_12 = t0;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = words2(x3_8);
	let t3 = words2(x3_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `fx_removing`.
pub(super) unsafe fn if16236dec3605959(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t1, 120);
	let t3 = splat(2u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t7, 120);
		let t9 = splat(1u32);
		let t10 = ceq_r(t8, t9);
		t6 = bsl_r(t5, t10, t6);
	}
	let t11 = live & t6;
	let mut t12: R<2> = t6;
	if any(&t11) {
		let t13 = ix_on(t11, t0);
		let t14 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t13, 120);
		let t15 = Z2;
		let t16 = cne_r(t14, t15);
		t12 = bsl_r(t11, t16, t12);
	}
	res = t12;
	return res;
}

/// `consolidate_xpasses_items_inner`.
pub(super) unsafe fn if192fb9d4f5709b4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie4f9c64b44fae902(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie4f9c64b44fae902(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

