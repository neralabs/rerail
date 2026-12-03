//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_px_code`.
pub(super) unsafe fn ic2b53ac4928f2e10(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = id0261111f972eda2(l, lid0, live, x0, 520u32, x3);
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

/// `sk_group_add_own_rows`.
pub(super) unsafe fn ic2b7fe42df2b7339(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = ib2848828bbca413a(l, lid0, live, x1, x5, x2);
		i2b1f6a2982f4e197(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `phase_parts`.
pub(super) unsafe fn ic2c620df1c81021e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: *const u8, x4: u32) {
	let mut x6 = [[0u8; 48]; 8];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x4);
	let t1 = i4e95350f6e635b18(l, lid0, live, x1b, x1i, t0);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	x5_0 = ld_u32((t1.as_ptr() as *const u8) as *const u8, t3, 24);
	let t4 = ix_on(live, t2);
	x5_4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(4) as *const u8, t4, 24);
	let t5 = ix_on(live, t2);
	x5_8 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 24);
	let t6 = ix_on(live, t2);
	x5_12 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 24);
	let t7 = ix_on(live, t2);
	x5_16 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 24);
	let t8 = ix_on(live, t2);
	x5_20 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(20) as *const u8, t8, 24);
	let t9 = words2(live);
	for j in 0..8 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t10 = i183b90caa744ed11(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t11 = words2(t2);
	stj_u64(live, t10, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t11[j] as usize * 48));
	let t12 = i87bec004ce9d64c0(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t13 = i87bec004ce9d64c0(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t14 = t12 - t13;
	let t15 = words2(t2);
	stj_u64(live, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 48));
	let t16 = cat_w(lo(x5_12), Z2);
	let t17 = words2(t2);
	stj_u64(live, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 48));
	let t18 = cat_w(lo(x5_16), Z2);
	let t19 = words2(t2);
	stj_u64(live, t18, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t19[j] as usize * 48));
	let t20 = cat_w(lo(x5_8), Z2);
	let t21 = words2(t2);
	stj_u64(live, t20, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 48));
	let t22 = cat_w(lo(x5_20), Z2);
	let t23 = words2(t2);
	stj_u64(live, t22, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t23[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t24 = i9d514009506246fc(l, lid0, live, x3);
		let t25 = ix_on(live, t2);
		let t26 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t25, 48);
		let t27 = splat(t24);
		icebc6bd4484b74ed(l, lid0, live, x3, t27, t0, x7, t26);
		let t28 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `runs_first`.
pub(super) unsafe fn ic2cfa652d24348c0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i225409e879c226f2(l, lid0, live, x0);
	let t1 = i7cb0a6d71b7d99ed(l, lid0, live, x0, x1);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t1[r])));
	let t3: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t1[r])));
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = ib6e985dd9d3ad122(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8 = x1 + t7;
	res = ceq_r(t6, t8);
	return res;
}

/// `kill_place`.
pub(super) unsafe fn ic2e6caaa621da007(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = t3 * x6;
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<2> = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	x8 = t5 * x4;
	let t6: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = t1 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = splat(4u32);
				let t33 = t32 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x1 + cat_w(t35, Z2);
				let t37 = lda_u32(t36, t29);
				let t38: R<2>;
				let t39 = bits(&t29);
				if t39.count_ones() <= 2 {
					let t40 = words2(t37);
					let t41 = words2(x9);
					let mut t42 = [0u32; 8];
					let mut t43 = t39;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t40[j], t41[j]);
						t42[j] = if t44 { u32::MAX } else { 0 };
					}
					t38 = regs2(t42);
				} else {
					t38 = i242d02716d9b09dc(l, lid0, t29, x0b, x0i, t37, x9);
				}
				let t45 = t29 & t38;
				{
					let t46 = splat(1u32);
					let t47 = x15 + t46;
					x13 = bsl_r(t45, t47, x13);
				}
				let t48 = t29 & !t38;
				{
					x14 = bsl_r(t48, x15, x14);
				}
			}
			let t49 = x13 - x12;
			let t50 = x10 + t49;
			x10 = bsl_r(t22, t50, x10);
		}
		let t51 = t17 & live;
		let t52 = x12 + x4;
		x12 = bsl_r(t51, t52, x12);
	}
	res = x10;
	return res;
}

/// `sk_group_remove`.
pub(super) unsafe fn ic2ec4ce368bb2599(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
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
				i1d3f8600a5e05d33(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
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
		let t16 = iae61a24e5c3a5235(l, lid0, splat(u32::MAX), t13, t14, t12, t15);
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
		let t39 = iae61a24e5c3a5235(l, lid0, t23, t36, t37, t35, t38);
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

/// `src_get`.
pub(super) unsafe fn ic2ec6a7be336480a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 304);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 304);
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
		let t16 = i5ad35f916d811bd9(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 304);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 304);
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

/// `rr_child`.
pub(super) unsafe fn ic314471a03fce3c3(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i9171fdd4555ea32a(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i6626f76e0bd068db(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `chunks_hold`.
pub(super) unsafe fn ic32376666e416898(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z4;
	x2 = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t0: R<2> = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<2> = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32))));
	let t6 = i7854d5b16008f027(l, lid0, live, x0, x1);
	let t7: R<2> = lo(t5);
	let t8 = cat_w(t7, Z2) * t6;
	res = t4 + t8;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn ic32ca02fe5bc3792(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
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
	iae650d0a29f9a758(l, lid0, live, x0, x1, x2);
}

/// `probe_of2`.
pub(super) unsafe fn ic34f39e1973b60a3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>, x4: u32, x5: R<4>) -> [[u8; 184]; 8] {
	let mut x6 = [[0u8; 184]; 8];
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	if !any(&live) { return res; }
	let t0 = ibba64ede01c9ab03(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
	let t2 = splat(2u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t4[j] as usize * 184));
	let t5 = splat64((x2 as u64) | (x4 as u64).wrapping_shl(4u64 as u32));
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 184));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 184));
	let t8 = words2(t3);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t8[j] as usize * 184));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `reach`.
pub(super) unsafe fn ic39b5577d2f0ba3d(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = t0 & live;
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: R<2> = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = id4dc394187a5c3ac(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `state_end`.
pub(super) unsafe fn ic456bd3858f50895(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i4560adcb0cc2c4fa(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(7);
		let t6 = words2(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `ord_a1`.
pub(super) unsafe fn ic4e8741f44147df2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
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

/// `ic_words`.
#[inline]
pub(super) unsafe fn ic5274842bcb4f6c2(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn ic5998b3cd168d2d8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x22, mut x24] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	let t15 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
	let t16 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z2;
	let t19 = ceq_r(t17, t18);
	let t20: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[r])));
	if any(&t20) {
		let t21: R<4>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = regs4(t23);
		let t27 = i617288eb7810a06e(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t28: R<2>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = regs2(t30);
			let t33 = splat(3u32);
			let t34 = t28 - t33;
			let t35 = splat(x20);
			let t36 = t34 + t35;
			let t37 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t36);
			let t38: R<4>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 16];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[8 + j] = vgetq_lane_u32::<0>(t43[2]);
			}
			t38 = regs4(t40);
			let t44: R<2>;
			let t45 = bits(&t20);
			let t46 = words4(t38);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t49, t50, (t46[8 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = regs2(t47);
			x22 = t44;
			let t52 = splat(4294967295u32);
			let t53 = ceq_r(x22, t52);
			let mut t54 = Z2;
			let t55 = t20 & t53;
			let t56 = t20 & !t53;
			{
				t54 = bsl_r(t55, t18, t54);
			}
			{
				t54 = bsl_r(t56, x22, t54);
			}
			let t57 = bits(&t20);
			if t57 != 0 {
			    let j = 31 - t57.leading_zeros() as usize;
			    (x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(words2(t54)[j]);
			}
			let t58 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t59 = i29b600bfa9ac520f(l, lid0, arg0, x16, x17, x13);
	x24 = t18;
	x25 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x26 = x9;
	loop {
		let t60 = iota(x26);
		let t61 = splat(x25);
		let t62 = clt_r(t60, t61);
		if !all(&t62) { break; }
		let t63 = ia6f2b339628e867c(l, lid0, splat(u32::MAX), t59.as_ptr(), x26);
		let mut t64 = Z2;
		let t65 = !t63;
		{
			let t66 = splat(1u32);
			t64 = bsl_r(t63, t66, t64);
		}
		{
			t64 = bsl_r(t65, t18, t64);
		}
		x24 = x24 + t64;
		x26 = x26.wrapping_add(x10);
	}
	let mut t67 = live;
	loop {
		let t68 = iota(x26);
		let t69 = splat(x25);
		let t70 = clt_r(t68, t69);
		t67 = t67 & t70;
		if !any(&t67) { break; }
		let t71: R<2>;
		let t72 = bits(&t67);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 8];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i54e2463060880eb8(l, lid0, t59.as_ptr(), x26.wrapping_add(j as u32));
				t73[j] = vgetq_lane_u32::<0>(t75[0]);
			}
			t71 = regs2(t73);
		} else {
			t71 = ia6f2b339628e867c(l, lid0, t67, t59.as_ptr(), x26);
		}
		let mut t76 = Z2;
		let t77 = t67 & t71;
		let t78 = t67 & !t71;
		{
			let t79 = splat(1u32);
			t76 = bsl_r(t77, t79, t76);
		}
		{
			t76 = bsl_r(t78, t18, t76);
		}
		let t80 = x24 + t76;
		x24 = bsl_r(t67, t80, x24);
		let t81 = t67 & live;
		x26 = x26.wrapping_add(x10);
	}
	let t82 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t82);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t83 = ceq_r(t17, t18);
		let t84 = live & t83;
		{
			let t85 = bits(&t84);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(words2(x24)[j]);
			}
		}
	}
}

/// `ch_lower`.
pub(super) unsafe fn ic59c50cb90d28871(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z2; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z4; 18];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i387df36babf3e81f(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z2;
		x5 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t10);
		x8 = i78a183539e90aee7(l, lid0, live, x0, x1, x5, x6);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			let t17 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<4>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = regs4(t20);
		} else {
			let t24 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i9f574f4b1cebf647(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28 = cne_r(x18, t1);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			x16 = i13051206617fb895(l, lid0, t27, x0, x18);
			x17 = i01879d3765351561(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = ib22974c45b223b2c(l, lid0, t27, t5, t29, x18, t30);
			let t32 = ne64(t31, x9);
			let t33 = t27 & t32;
			{
				let t34 = x14;
				x14 = x14 - t33;
				let t35 = splat(x3);
				let t36 = ceq_r(x14, t35);
				let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t36[r])));
				let t38 = t33 & t37;
				{
					x11 = bsl_r(t38, x18, x11);
					x12 = bsl_r(t38, x13, x12);
				}
			}
			let t39 = x13;
			x13 = x13 - t27;
			let t40 = t27 & live;
			let t41 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i9f574f4b1cebf647(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42 = !x8;
		let t43 = x14 + t9;
		let t44 = splat(x3);
		let t45 = ceq_r(t44, t43);
		x19 = t42 & t45;
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = i5728bf7ef0f39828(l, lid0, live, x0, x5, x6, t46, t47);
		let t48: R<2> = lo(x5);
		let t49 = x4 + t8;
		let t50 = words2(t49);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<2> = lo(x6);
		let t52 = splat(4u32);
		let t53 = x4 + t52;
		let t54 = words2(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55: R<2> = lo(x7);
		let t56 = splat(8u32);
		let t57 = x4 + t56;
		let t58 = words2(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = i6c44a9e2794e38b7(l, lid0, live, x0, x5);
		let t60 = splat(12u32);
		let t61 = x4 + t60;
		let t62 = words2(t61);
		stj_u32(live, t59, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let t63 = splat(16u32);
		let t64 = x4 + t63;
		let t65 = words2(t64);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t65[j] as usize * 1));
		let mut t66 = Z2;
		let t67 = live & x8;
		let t68 = live & !x8;
		{
			t66 = bsl_r(t67, t8, t66);
		}
		{
			let mut t69 = Z2;
			let t70 = t68 & x19;
			let t71 = t68 & !x19;
			{
				t69 = bsl_r(t70, t10, t69);
			}
			{
				t69 = bsl_r(t71, t9, t69);
			}
			t66 = bsl_r(t68, t69, t66);
		}
		let t72 = splat(20u32);
		let t73 = x4 + t72;
		let t74 = words2(t73);
		stj_u32(live, t66, |j| (x1 as *mut u8).add(t74[j] as usize * 1));
		let mut t75 = Z2;
		let t76 = live & x19;
		let t77 = live & !x19;
		{
			t75 = bsl_r(t76, t9, t75);
		}
		{
			t75 = bsl_r(t77, t8, t75);
		}
		let t78 = x13 + t75;
		let t79 = splat(24u32);
		let t80 = x4 + t79;
		let t81 = words2(t80);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(28u32);
		let t83 = x4 + t82;
		let t84 = words2(t83);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(32u32);
		let t86 = x4 + t85;
		let t87 = words2(t86);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(36u32);
		let t89 = x4 + t88;
		let t90 = words2(t89);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(40u32);
		let t92 = x4 + t91;
		let t93 = splat(x3);
		let t94 = words2(t92);
		stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(44u32);
		let t96 = x4 + t95;
		let t97 = words2(t96);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		x21 = t60;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t25;
		x26 = t25;
		let t98 = live & x19;
		if any(&t98) {
			let t99 = t52 * x21;
			let t100 = x4 + t99;
			let t101 = splat(7u32);
			let t102 = words2(t100);
			stj_u32(t98, t101, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<2> = lo(x7);
			let t104 = x21 + t9;
			let t105 = t52 * t104;
			let t106 = x4 + t105;
			let t107 = words2(t106);
			stj_u32(t98, t103, |j| (x1 as *mut u8).add(t107[j] as usize * 1));
			let t108 = x21 + t10;
			let t109 = t52 * t108;
			let t110 = x4 + t109;
			let t111 = words2(t110);
			stj_u32(t98, x20, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112 = splat(3u32);
			let t113 = x21 + t112;
			let t114 = t52 * t113;
			let t115 = x4 + t114;
			let t116 = splat(511u32);
			let t117 = words2(t115);
			stj_u32(t98, t116, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
			let t118 = x21 + t52;
			let t119 = t52 * t118;
			let t120 = x4 + t119;
			let t121 = words2(t120);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(5u32);
			let t123 = x21 + t122;
			let t124 = t52 * t123;
			let t125 = x4 + t124;
			let t126 = words2(t125);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = splat(6u32);
			let t128 = x21 + t127;
			let t129 = t52 * t128;
			let t130 = x4 + t129;
			let t131 = words2(t130);
			stj_u32(t98, t8, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
			x27 = t8;
			x28 = 0u32;
			let mut t132 = t98;
			loop {
				let t133 = splat(x28);
				let t134 = clt_r(t133, x20);
				t132 = t132 & t134;
				if !any(&t132) { break; }
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat64(((-1i32) as i64) as u64);
				let t137 = splat(x28);
				x29 = ica02a8d495f8552f(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138 = ceq_r(x29, t1);
				let t139 = t132 & t138;
				{
					res = bsl_r(t139, t56, res);
					live = live & !t139;
				}
				let t140 = t132 & live;
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z2);
					x31 = i2afc7e395419e2b5(l, lid0, t140, x0, x5, t141, &mut x30);
					x32 = t8;
					let t142 = x21 + t56;
					let t143 = splat(4u32.wrapping_mul(x28));
					x33 = t142 + t143;
					let t144 = t52 * x33;
					let t145 = x4 + t144;
					let t146 = words2(t145);
					stj_u32(t140, t8, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
					let t147 = ceq_r(x31, t9);
					let t148 = t140 & t147;
					if any(&t148) {
						let t149: R<2>;
						let t150 = bits(&t148);
						if t150.count_ones() <= 2 {
							let t151 = words2(x4);
							let t152 = words2(x33);
							let t153 = words4(x30);
							let mut t154 = [0u32; 8];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[8 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = regs2(t154);
						} else {
							t149 = i54bcb1da4862f156(l, lid0, t148, x1, x4, x33, x30);
						}
						x34 = t149;
						let t157 = cne_r(x34, t1);
						let t158 = t148 & t157;
						if any(&t158) {
							x31 = bsl_r(t158, t112, x31);
							let t159 = x34 + t9;
							let t160 = t52 * t159;
							let t161 = x4 + t160;
							let t162 = ix_on(t158, t161);
							let t163 = ld_u32(x1 as *const u8, t162, 1);
							x32 = bsl_r(t158, t163, x32);
						}
						let t164 = t148 & !t157;
						{
							let t165: R<2>;
							let t166 = bits(&t164);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = regs2(t167);
							} else {
								let t170 = i1810c14a5cd977f1(l, lid0, t164, 0u32, 254u32, x28);
								t165 = splat(t170);
							}
							x32 = bsl_r(t164, t165, x32);
						}
					}
					let t171 = t140 & !t147;
					if any(&t171) {
						let t172 = ceq_r(x31, t127);
						let t173 = t171 & t172;
						{
							res = bsl_r(t173, t127, res);
							live = live & !t173;
						}
						let t174 = t171 & !t172;
						if any(&t174) {
							let t175 = ceq_r(x31, t8);
							let t176 = t174 & t175;
							{
								res = bsl_r(t176, t56, res);
								live = live & !t176;
							}
						}
					}
					let t177 = t140 & live;
					if any(&t177) {
						let t178 = ceq_r(x31, t52);
						let t179 = ceq_r(x31, t122);
						let t180 = t178 | t179;
						let t181 = t177 & t180;
						{
							let t182 = splat(1u32.wrapping_shl(x28 as u32));
							let t183 = x27 | t182;
							x27 = bsl_r(t181, t183, x27);
						}
						let t184 = t52 * x33;
						let t185 = x4 + t184;
						let t186 = words2(t185);
						stj_u32(t177, x31, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
						let t187 = x33 + t9;
						let t188 = t52 * t187;
						let t189 = x4 + t188;
						let t190 = words2(t189);
						stj_u32(t177, x32, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191: R<2> = lo(x30);
						let t192 = x33 + t10;
						let t193 = t52 * t192;
						let t194 = x4 + t193;
						let t195 = words2(t194);
						stj_u32(t177, t191, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = shr64(x30, 32u64 as u32);
						let t197: R<2> = lo(t196);
						let t198 = x33 + t112;
						let t199 = t52 * t198;
						let t200 = x4 + t199;
						let t201 = words2(t200);
						stj_u32(t177, t197, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
					}
				}
				let t202 = t132 & live;
				let t203 = x28;
				x28 = x28.wrapping_add(1u32);
				t132 = t132 & live;
			}
			let t204 = t98 & live;
			if any(&t204) {
				let t205 = x21 + t101;
				let t206 = t52 * t205;
				let t207 = x4 + t206;
				let t208 = words2(t207);
				stj_u32(t204, x27, |j| (x1 as *mut u8).add(t208[j] as usize * 1));
				let t209 = t52 * x20;
				let t210 = t56 + t209;
				let t211 = x21 + t210;
				x21 = bsl_r(t204, t211, x21);
				x22 = bsl_r(t204, t9, x22);
				let t212 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = bsl_r(t204, t212, x24);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t213 = live;
			loop {
				let t214 = splat(x35);
				let t215 = clt_r(t214, x13);
				t213 = t213 & t215;
				if !any(&t213) { break; }
				let t216 = cne_r(x11, t1);
				let t217: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t216[r])));
				let t218 = t213 & t217;
				{
					x36 = bsl_r(t218, x11, x36);
				}
				let t219 = t213 & !t217;
				if any(&t219) {
					let t220 = i9f574f4b1cebf647(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = bsl_r(t219, t220, x36);
					let t221 = ceq_r(x36, x11);
					let t222 = t219 & t221;
					if any(&t222) {
						let t223 = i13051206617fb895(l, lid0, t222, x0, x36);
						x25 = bsl_w(t222, t223, x25);
						let t224 = i01879d3765351561(l, lid0, t222, x0, x36);
						x26 = bsl_w(t222, t224, x26);
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = bsl_r(t222, t225, x23);
						let t226 = i9f574f4b1cebf647(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = bsl_r(t222, t226, x36);
					}
					let t227 = i13051206617fb895(l, lid0, t219, x0, x36);
					x25 = bsl_w(t219, t227, x25);
					let t228 = i01879d3765351561(l, lid0, t219, x0, x36);
					x26 = bsl_w(t219, t228, x26);
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = bsl_r(t219, t229, x23);
				}
				x37 = i13051206617fb895(l, lid0, t213, x0, x36);
				x38 = i01879d3765351561(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t231);
				x41 = i5728bf7ef0f39828(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232 = cne_r(x11, t1);
				x42 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[r])));
				let t233 = ceq_r(x11, t1);
				let t234 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t235 = t233 | t234;
				let mut t236 = Z2;
				let t237 = t213 & t235;
				let t238 = t213 & !t235;
				{
					let t239 = splat(x35);
					t236 = bsl_r(t237, t239, t236);
				}
				{
					let t240 = splat(x35);
					let t241 = cgt_r(t240, x12);
					let mut t242 = Z2;
					let t243 = t238 & t241;
					let t244 = t238 & !t241;
					{
						t242 = bsl_r(t243, t9, t242);
					}
					{
						t242 = bsl_r(t244, t8, t242);
					}
					let t245 = splat(x35.wrapping_sub(1u32));
					let t246 = t245 + t242;
					t236 = bsl_r(t238, t246, t236);
				}
				x43 = t236;
				let t247 = ceq_r(x11, t1);
				let t248 = eq64(x39, x9);
				let t249 = t247 | t248;
				let mut t250 = Z2;
				let t251 = t213 & t249;
				let t252 = t213 & !t249;
				{
					t250 = bsl_r(t251, t8, t250);
				}
				{
					let mut t253 = Z2;
					let t254 = t252 & x42;
					let t255 = t252 & !x42;
					{
						t253 = bsl_r(t254, t10, t253);
					}
					{
						let t256 = clt_r(x43, x12);
						let mut t257 = Z2;
						let t258 = t255 & t256;
						let t259 = t255 & !t256;
						{
							t257 = bsl_r(t258, t52, t257);
						}
						{
							let t260 = splat(3u32);
							t257 = bsl_r(t259, t260, t257);
						}
						t253 = bsl_r(t255, t257, t253);
					}
					t250 = bsl_r(t252, t253, t250);
				}
				x44 = t250;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t261 = t213;
				loop {
					let t262 = splat(x47);
					let t263 = clt_r(t262, x41);
					t261 = t261 & t263;
					if !any(&t261) { break; }
					let t264 = splat(x47);
					x48 = ica02a8d495f8552f(l, lid0, t261, x0, x5, x6, x37, x38, t264);
					let t265 = ceq_r(x48, t1);
					let t266 = t261 & t265;
					{
						res = bsl_r(t266, t56, res);
						live = live & !t266;
					}
					let t267 = t261 & live;
					if any(&t267) {
						let t268 = cat_w(lo(x48), Z2);
						x50 = i2afc7e395419e2b5(l, lid0, t267, x0, x5, t268, &mut x49);
						let t269 = ceq_r(x50, t8);
						let t270 = t267 & t269;
						{
							res = bsl_r(t270, t56, res);
							live = live & !t270;
						}
						let t271 = t267 & live;
						if any(&t271) {
							let t272 = ceq_r(x50, t9);
							let t273 = t271 & t272;
							let mut t274: R<2> = t272;
							if any(&t273) {
								let t275: R<2>;
								let t276 = bits(&t273);
								if t276.count_ones() <= 2 {
									let t277 = words2(x4);
									let t278 = words2(x21);
									let t279 = words4(x49);
									let mut t280 = [0u32; 8];
									let mut t281 = t276;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t277[j], t278[j], ((t279[8 + j] as u64) << 32 | t279[j] as u64) as i64);
										t280[j] = t282;
									}
									t275 = regs2(t280);
								} else {
									t275 = i54bcb1da4862f156(l, lid0, t273, x1, x4, x21, x49);
								}
								let t283 = ceq_r(t275, t1);
								t274 = bsl_r(t273, t283, t274);
							}
							let t284 = t271 & t274;
							{
								let t285 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = bsl_r(t284, t285, x45);
							}
							let t286 = splat(6u32);
							let t287 = ceq_r(x50, t286);
							let t288 = t271 & t287;
							{
								let t289 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = bsl_r(t288, t289, x46);
							}
						}
					}
					let t290 = t261 & live;
					let t291 = x47;
					x47 = x47.wrapping_add(1u32);
					t261 = t261 & live;
				}
				let t292 = t213 & live;
				if any(&t292) {
					let t293 = eq64(x39, x9);
					let mut t294 = Z2;
					let t295 = t292 & t293;
					let t296 = t292 & !t293;
					{
						t294 = bsl_r(t295, t1, t294);
					}
					if any(&t296) {
						let t297: R<2>;
						let t298 = bits(&t296);
						if t298.count_ones() <= 2 {
							let t299 = words4(x40);
							let t300 = words2(x41);
							let mut t301 = [0u32; 8];
							let mut t302 = t298;
							while t302 != 0 {
								let j = t302.trailing_zeros() as usize;
								t302 &= t302 - 1;
								let t303 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t299[8 + j] as u64) << 32 | t299[j] as u64) as i64, t300[j]);
								t301[j] = t303;
							}
							t297 = regs2(t301);
						} else {
							t297 = ia7d0f0f6849ad5f8(l, lid0, t296, x1, x40, x41);
						}
						t294 = bsl_r(t296, t297, t294);
					}
					x51 = t294;
					x54 = t8;
					let t304 = eq64(x39, x9);
					let t305 = t292 & t304;
					if any(&t305) {
						x55 = t1;
						x56 = 0u32;
						let mut t306 = t305;
						loop {
							let t307 = ceq_r(x55, t1);
							let t308: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t307[r])));
							t306 = t306 & t308;
							if !any(&t306) { break; }
							let t309: R<4>;
							let t310 = bits(&t306);
							if t310.count_ones() <= 2 {
								let mut t311 = [0u32; 16];
								let mut t312 = t310;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t314: u64 = t313 as u64;
									t311[j] = t314 as u32;
									t311[8 + j] = (t314 >> 32) as u32;
								}
								t309 = regs4(t311);
							} else {
								let t315 = i2d811dd0d40d6ed8(l, lid0, t306, x1, 7u32.wrapping_add(x56));
								t309 = splat64(t315 as u64);
							}
							let t316 = ne64(t309, splat64(0i64 as u64));
							let t317 = t306 & t316;
							let mut t318: R<2> = t316;
							if any(&t317) {
								let t319: R<4>;
								let t320 = bits(&t317);
								if t320.count_ones() <= 2 {
									let mut t321 = [0u32; 16];
									let mut t322 = t320;
									while t322 != 0 {
										let j = t322.trailing_zeros() as usize;
										t322 &= t322 - 1;
										let t323 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t324: u64 = t323 as u64;
										t321[j] = t324 as u32;
										t321[8 + j] = (t324 >> 32) as u32;
									}
									t319 = regs4(t321);
								} else {
									let t325 = i2d811dd0d40d6ed8(l, lid0, t317, x1, 7u32.wrapping_add(x56));
									t319 = splat64(t325 as u64);
								}
								let t326 = eq64(t319, x40);
								t318 = bsl_r(t317, t326, t318);
							}
							let t327 = t306 & t318;
							{
								let t328 = splat(x56);
								x55 = bsl_r(t327, t328, x55);
							}
							let t329 = t306 & live;
							let t330 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t331 = ceq_r(x55, t1);
						let t332 = t305 & t331;
						{
							let t333 = splat(7u32);
							res = bsl_r(t332, t333, res);
							live = live & !t332;
						}
						let t334 = t305 & live;
						if any(&t334) {
							let t335 = x45 | x46;
							let t336 = t334 & t335;
							{
								res = bsl_r(t336, t231, res);
								live = live & !t336;
							}
							let t337 = t334 & live;
							if any(&t337) {
								x52 = bsl_r(t337, t231, x52);
								x53 = bsl_r(t337, x55, x53);
							}
						}
					}
					let t338 = t292 & !t304;
					if any(&t338) {
						let t339 = eq64(x39, x10);
						let t340 = t338 & t339;
						if any(&t340) {
							let t341 = !x42;
							let t342 = t341 & x45;
							let t343 = t340 & t342;
							{
								res = bsl_r(t343, t52, res);
								live = live & !t343;
							}
							let t344 = t340 & live;
							if any(&t344) {
								let mut t345 = Z2;
								let t346 = t344 & x42;
								let t347 = t344 & !x42;
								{
									t345 = bsl_r(t346, t9, t345);
								}
								{
									t345 = bsl_r(t347, t52, t345);
								}
								x52 = bsl_r(t344, t345, x52);
								let t348 = ceq_r(x51, t1);
								let mut t349 = Z2;
								let t350 = t344 & t348;
								let t351 = t344 & !t348;
								{
									let t352 = splat(255u32);
									t349 = bsl_r(t350, t352, t349);
								}
								{
									t349 = bsl_r(t351, x51, t349);
								}
								x53 = bsl_r(t344, t349, x53);
								x54 = bsl_r(t344, t9, x54);
							}
						}
						let t353 = t338 & !t339;
						if any(&t353) {
							let t354 = !x8;
							let t355 = x46 & t354;
							let t356 = !x19;
							let t357 = t355 & t356;
							let t358 = x45 | t357;
							let t359 = t353 & !t358;
							let mut t360: R<2> = t358;
							if any(&t359) {
								let t361 = !x8;
								let t362 = t359 & t361;
								let mut t363: R<2> = t361;
								if any(&t362) {
									let t364 = eq64(x40, x7);
									let t365 = t362 & !t364;
									let mut t366: R<2> = t364;
									if any(&t365) {
										let t367 = i716b424fdf467c2e(l, lid0, t365, x0, x40);
										t366 = bsl_r(t365, t367, t366);
									}
									t363 = bsl_r(t362, t366, t363);
								}
								t360 = bsl_r(t359, t363, t360);
							}
							x57 = t360;
							let t368 = x57 & x24;
							let t369 = x42 | t368;
							let mut t370 = Z2;
							let t371 = t353 & t369;
							let t372 = t353 & !t369;
							{
								t370 = bsl_r(t371, t9, t370);
							}
							{
								let mut t373 = Z2;
								let t374 = t372 & x57;
								let t375 = t372 & !x57;
								{
									t373 = bsl_r(t374, t10, t373);
								}
								{
									let t376 = splat(3u32);
									t373 = bsl_r(t375, t376, t373);
								}
								t370 = bsl_r(t372, t373, t370);
							}
							x52 = bsl_r(t353, t370, x52);
							let t377 = ceq_r(x51, t1);
							let mut t378 = Z2;
							let t379 = t353 & t377;
							let t380 = t353 & !t377;
							{
								let t381 = splat(255u32);
								t378 = bsl_r(t379, t381, t378);
							}
							{
								t378 = bsl_r(t380, x51, t378);
							}
							x53 = bsl_r(t353, t378, x53);
						}
					}
					let t382 = t292 & live;
					if any(&t382) {
						x58 = t1;
						x59 = splat(255u32);
						let t383 = ceq_r(x52, t9);
						let t384 = ceq_r(x52, t10);
						let t385 = t383 | t384;
						let t386 = t382 & t385;
						if any(&t386) {
							let t387 = ceq_r(x51, t1);
							let mut t388 = Z2;
							let t389 = t386 & t387;
							let t390 = t386 & !t387;
							{
								t388 = bsl_r(t389, t1, t388);
							}
							if any(&t390) {
								let t391: R<2>;
								let t392 = bits(&t390);
								if t392.count_ones() <= 2 {
									let t393 = words2(x51);
									let mut t394 = [0u32; 8];
									let mut t395 = t392;
									while t395 != 0 {
										let j = t395.trailing_zeros() as usize;
										t395 &= t395 - 1;
										let t396 = icf4397005e52595b(l, lid0, splat(u32::MAX), t393[j]);
										t394[j] = t396;
									}
									t391 = regs2(t394);
								} else {
									t391 = i85d1fdb37ae7eb81(l, lid0, t390, x51);
								}
								t388 = bsl_r(t390, t391, t388);
							}
							x60 = t388;
							x61 = t1;
							let t397 = cne_r(x60, t1);
							let t398 = t386 & t397;
							if any(&t398) {
								x62 = ica02a8d495f8552f(l, lid0, t398, x0, x5, x6, x37, x38, x60);
								let t399 = cne_r(x62, t1);
								let t400 = t398 & t399;
								let mut t401: R<2> = t399;
								if any(&t400) {
									let t402 = cat_w(lo(x62), Z2);
									let t403 = i2afc7e395419e2b5(l, lid0, t400, x0, x5, t402, &mut x63);
									let t404 = ceq_r(t403, t9);
									t401 = bsl_r(t400, t404, t401);
								}
								let t405 = t398 & t401;
								if any(&t405) {
									let t406: R<2>;
									let t407 = bits(&t405);
									if t407.count_ones() <= 2 {
										let t408 = words2(x4);
										let t409 = words2(x21);
										let t410 = words4(x63);
										let mut t411 = [0u32; 8];
										let mut t412 = t407;
										while t412 != 0 {
											let j = t412.trailing_zeros() as usize;
											t412 &= t412 - 1;
											let t413 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t408[j], t409[j], ((t410[8 + j] as u64) << 32 | t410[j] as u64) as i64);
											t411[j] = t413;
										}
										t406 = regs2(t411);
									} else {
										t406 = i54bcb1da4862f156(l, lid0, t405, x1, x4, x21, x63);
									}
									x64 = t406;
									let t414 = cne_r(x64, t1);
									let t415 = t405 & t414;
									if any(&t415) {
										let t416 = x64 + t9;
										let t417 = t52 * t416;
										let t418 = x4 + t417;
										let t419 = ix_on(t415, t418);
										x65 = ld_u32(x1 as *const u8, t419, 1);
										let t420: R<2>;
										let t421 = bits(&t415);
										if t421.count_ones() <= 2 {
											let t422 = words2(x65);
											let mut t423 = [0u32; 8];
											let mut t424 = t421;
											while t424 != 0 {
												let j = t424.trailing_zeros() as usize;
												t424 &= t424 - 1;
												let t425 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t422[j]);
												t423[j] = t425;
											}
											t420 = regs2(t423);
										} else {
											t420 = i08a8dcbf66ebc119(l, lid0, t415, x65);
										}
										let t426 = splat(6u32);
										let t427 = clt_r(t420, t426);
										let t428 = t415 & t427;
										let mut t429: R<2> = t427;
										if any(&t428) {
											let t430: R<2>;
											let t431 = bits(&t428);
											if t431.count_ones() <= 2 {
												let t432 = words2(x65);
												let mut t433 = [0u32; 8];
												let mut t434 = t431;
												while t434 != 0 {
													let j = t434.trailing_zeros() as usize;
													t434 &= t434 - 1;
													let t435 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t432[j]);
													t433[j] = t435;
												}
												t430 = regs2(t433);
											} else {
												t430 = i573ef13bf854d876(l, lid0, t428, x65);
											}
											let t436: R<2>;
											let t437 = bits(&t428);
											if t437.count_ones() <= 2 {
												let t438 = words2(x65);
												let mut t439 = [0u32; 8];
												let mut t440 = t437;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t438[j]);
													t439[j] = t441;
												}
												t436 = regs2(t439);
											} else {
												t436 = i08a8dcbf66ebc119(l, lid0, t428, x65);
											}
											let t442: R<2>;
											let t443 = bits(&t428);
											if t443.count_ones() <= 2 {
												let t444 = words2(t436);
												let mut t445 = [0u32; 8];
												let mut t446 = t443;
												while t446 != 0 {
													let j = t446.trailing_zeros() as usize;
													t446 &= t446 - 1;
													let t447 = icf4397005e52595b(l, lid0, splat(u32::MAX), t444[j]);
													t445[j] = t447;
												}
												t442 = regs2(t445);
											} else {
												t442 = i85d1fdb37ae7eb81(l, lid0, t428, t436);
											}
											let t448 = ceq_r(t430, t442);
											t429 = bsl_r(t428, t448, t429);
										}
										let t449 = t415 & t429;
										{
											x61 = bsl_r(t449, x65, x61);
										}
									}
								}
							}
							let t450 = cne_r(x61, t1);
							let t451 = t386 & t450;
							{
								let t452: R<2>;
								let t453 = bits(&t451);
								if t453.count_ones() <= 2 {
									let t454 = words2(x61);
									let mut t455 = [0u32; 8];
									let mut t456 = t453;
									while t456 != 0 {
										let j = t456.trailing_zeros() as usize;
										t456 &= t456 - 1;
										let t457 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t454[j]);
										t455[j] = t457;
									}
									t452 = regs2(t455);
								} else {
									t452 = ia483ae27748a776f(l, lid0, t451, x61);
								}
								x59 = bsl_r(t451, t452, x59);
							}
							let t458 = t386 & !t450;
							{
								let t459 = splat(6u32);
								let t460 = ceq_r(x51, t459);
								let t461 = x8 & t460;
								let t462 = !t461;
								let t463 = t462 | x42;
								let t464 = t458 & t463;
								{
									x58 = bsl_r(t464, x22, x58);
									x59 = bsl_r(t464, x22, x59);
									let t465 = x22;
									x22 = x22 - t464;
								}
							}
						}
						let t466 = t52 * x21;
						let t467 = x4 + t466;
						let t468 = words2(t467);
						stj_u32(t382, x52, |j| (x1 as *mut u8).add(t468[j] as usize * 1));
						let t469: R<2> = lo(x40);
						let t470 = x21 + t9;
						let t471 = t52 * t470;
						let t472 = x4 + t471;
						let t473 = words2(t472);
						stj_u32(t382, t469, |j| (x1 as *mut u8).add(t473[j] as usize * 1));
						let t474 = x21 + t10;
						let t475 = t52 * t474;
						let t476 = x4 + t475;
						let t477 = words2(t476);
						stj_u32(t382, x41, |j| (x1 as *mut u8).add(t477[j] as usize * 1));
						let t478: R<2> = R(core::array::from_fn(|r| vshlq_u32(x44[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t479 = x53 | t478;
						let t480: R<2> = R(core::array::from_fn(|r| vshlq_u32(x54[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t481 = t479 | t480;
						let t482 = splat(3u32);
						let t483 = x21 + t482;
						let t484 = t52 * t483;
						let t485 = x4 + t484;
						let t486 = words2(t485);
						stj_u32(t382, t481, |j| (x1 as *mut u8).add(t486[j] as usize * 1));
						let t487: R<2> = lo(x37);
						let t488 = x21 + t52;
						let t489 = t52 * t488;
						let t490 = x4 + t489;
						let t491 = words2(t490);
						stj_u32(t382, t487, |j| (x1 as *mut u8).add(t491[j] as usize * 1));
						let t492: R<2> = lo(x38);
						let t493 = x21 + t231;
						let t494 = t52 * t493;
						let t495 = x4 + t494;
						let t496 = words2(t495);
						stj_u32(t382, t492, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
						let t497 = splat(6u32);
						let t498 = x21 + t497;
						let t499 = t52 * t498;
						let t500 = x4 + t499;
						let t501 = words2(t500);
						stj_u32(t382, x58, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
						x66 = t8;
						x67 = 0u32;
						let mut t502 = t382;
						loop {
							let t503 = splat(x67);
							let t504 = clt_r(t503, x41);
							t502 = t502 & t504;
							if !any(&t502) { break; }
							let t505 = splat(x67);
							x68 = ica02a8d495f8552f(l, lid0, t502, x0, x5, x6, x37, x38, t505);
							let t506 = cat_w(lo(x68), Z2);
							x70 = i2afc7e395419e2b5(l, lid0, t502, x0, x5, t506, &mut x69);
							x71 = t8;
							let t507 = x21 + t56;
							let t508 = splat(4u32.wrapping_mul(x67));
							x72 = t507 + t508;
							let t509 = t52 * x72;
							let t510 = x4 + t509;
							let t511 = words2(t510);
							stj_u32(t502, t8, |j| (x1 as *mut u8).add(t511[j] as usize * 1));
							let t512 = ceq_r(x70, t9);
							let t513 = t502 & t512;
							if any(&t513) {
								let t514: R<2>;
								let t515 = bits(&t513);
								if t515.count_ones() <= 2 {
									let t516 = words2(x4);
									let t517 = words2(x72);
									let t518 = words4(x69);
									let mut t519 = [0u32; 8];
									let mut t520 = t515;
									while t520 != 0 {
										let j = t520.trailing_zeros() as usize;
										t520 &= t520 - 1;
										let t521 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t516[j], t517[j], ((t518[8 + j] as u64) << 32 | t518[j] as u64) as i64);
										t519[j] = t521;
									}
									t514 = regs2(t519);
								} else {
									t514 = i54bcb1da4862f156(l, lid0, t513, x1, x4, x72, x69);
								}
								x73 = t514;
								let t522 = cne_r(x73, t1);
								let t523 = cge_r(x73, x21);
								let t524 = t522 & t523;
								let t525 = t513 & t524;
								if any(&t525) {
									x70 = bsl_r(t525, t482, x70);
									let t526 = x73 + t9;
									let t527 = t52 * t526;
									let t528 = x4 + t527;
									let t529 = ix_on(t525, t528);
									let t530 = ld_u32(x1 as *const u8, t529, 1);
									x71 = bsl_r(t525, t530, x71);
								}
								let t531 = t513 & !t524;
								if any(&t531) {
									let t532 = cne_r(x73, t1);
									let t533 = t531 & t532;
									if any(&t533) {
										x70 = bsl_r(t533, t10, x70);
										let t534 = x73 + t9;
										let t535 = t52 * t534;
										let t536 = x4 + t535;
										let t537 = ix_on(t533, t536);
										let t538 = ld_u32(x1 as *const u8, t537, 1);
										x71 = bsl_r(t533, t538, x71);
									}
									let t539 = t531 & !t532;
									{
										let t540 = cne_r(x51, t1);
										let t541 = x8 & t540;
										let t542 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t543 = t541 & t542;
										let t544 = t539 & t543;
										{
											let t545: R<2>;
											let t546 = bits(&t544);
											if t546.count_ones() <= 2 {
												let mut t547 = [0u32; 8];
												let mut t548 = t546;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t547[j] = t549;
												}
												t545 = regs2(t547);
											} else {
												let t550 = i1810c14a5cd977f1(l, lid0, t544, 255u32, 255u32, 0u32);
												t545 = splat(t550);
											}
											x71 = bsl_r(t544, t545, x71);
										}
										let t551 = t539 & !t543;
										{
											let t552 = ceq_r(x51, t1);
											let mut t553 = Z2;
											let t554 = t551 & t552;
											let t555 = t551 & !t552;
											{
												let t556 = splat(254u32);
												t553 = bsl_r(t554, t556, t553);
											}
											{
												t553 = bsl_r(t555, x51, t553);
											}
											let t557: R<2>;
											let t558 = bits(&t551);
											if t558.count_ones() <= 2 {
												let t559 = words2(x59);
												let t560 = words2(t553);
												let mut t561 = [0u32; 8];
												let mut t562 = t558;
												while t562 != 0 {
													let j = t562.trailing_zeros() as usize;
													t562 &= t562 - 1;
													let t563 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t559[j], t560[j], x67);
													t561[j] = t563;
												}
												t557 = regs2(t561);
											} else {
												t557 = ice59b9c68fba87dd(l, lid0, t551, x59, t553, x67);
											}
											x71 = bsl_r(t551, t557, x71);
										}
									}
								}
							}
							let t564 = ceq_r(x70, t10);
							let t565 = ceq_r(x70, t52);
							let t566 = t564 | t565;
							let t567 = ceq_r(x70, t231);
							let t568 = t566 | t567;
							let t569 = t502 & t568;
							{
								let t570 = splat(1u32.wrapping_shl(x67 as u32));
								let t571 = x66 | t570;
								x66 = bsl_r(t569, t571, x66);
							}
							let t572 = t52 * x72;
							let t573 = x4 + t572;
							let t574 = words2(t573);
							stj_u32(t502, x70, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575 = x72 + t9;
							let t576 = t52 * t575;
							let t577 = x4 + t576;
							let t578 = words2(t577);
							stj_u32(t502, x71, |j| (x1 as *mut u8).add(t578[j] as usize * 1));
							let t579: R<2> = lo(x69);
							let t580 = x72 + t10;
							let t581 = t52 * t580;
							let t582 = x4 + t581;
							let t583 = words2(t582);
							stj_u32(t502, t579, |j| (x1 as *mut u8).add(t583[j] as usize * 1));
							let t584 = shr64(x69, 32u64 as u32);
							let t585: R<2> = lo(t584);
							let t586 = x72 + t482;
							let t587 = t52 * t586;
							let t588 = x4 + t587;
							let t589 = words2(t588);
							stj_u32(t502, t585, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
							let t590 = t502 & live;
							let t591 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t592 = splat(7u32);
						let t593 = x21 + t592;
						let t594 = t52 * t593;
						let t595 = x4 + t594;
						let t596 = words2(t595);
						stj_u32(t382, x66, |j| (x1 as *mut u8).add(t596[j] as usize * 1));
						let t597 = t52 * x41;
						let t598 = t56 + t597;
						let t599 = x21 + t598;
						x21 = bsl_r(t382, t599, x21);
						let t600 = ne64(x39, x9);
						let t601 = t382 & t600;
						{
							let t602 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = bsl_r(t601, t602, x24);
						}
					}
				}
				let t603 = t213 & live;
				let t604 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = t213 & live;
			}
			if any(&live) {
				let t605 = live & x19;
				if any(&t605) {
					let t606 = t52 * x21;
					let t607 = x4 + t606;
					let t608 = words2(t607);
					stj_u32(t605, t56, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
					let t609: R<2> = lo(x7);
					let t610 = x21 + t9;
					let t611 = t52 * t610;
					let t612 = x4 + t611;
					let t613 = words2(t612);
					stj_u32(t605, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
					let t614 = x21 + t10;
					let t615 = t52 * t614;
					let t616 = x4 + t615;
					let t617 = words2(t616);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t617[j] as usize * 1));
					let t618 = splat(3u32);
					let t619 = x21 + t618;
					let t620 = t52 * t619;
					let t621 = x4 + t620;
					let t622 = splat(255u32);
					let t623 = words2(t621);
					stj_u32(t605, t622, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
					let t624 = x21 + t52;
					let t625 = t52 * t624;
					let t626 = x4 + t625;
					let t627 = words2(t626);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
					let t628 = splat(5u32);
					let t629 = x21 + t628;
					let t630 = t52 * t629;
					let t631 = x4 + t630;
					let t632 = words2(t631);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
					let t633 = splat(6u32);
					let t634 = x21 + t633;
					let t635 = t52 * t634;
					let t636 = x4 + t635;
					let t637 = words2(t636);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t637[j] as usize * 1));
					let t638 = splat(7u32);
					let t639 = x21 + t638;
					let t640 = t52 * t639;
					let t641 = x4 + t640;
					let t642 = words2(t641);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t642[j] as usize * 1));
					let t643 = x4 + t82;
					let t644 = words2(t643);
					stj_u32(t605, x22, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					res = bsl_r(t605, t8, res);
					live = live & !t605;
				}
				if any(&live) {
					let t645 = t52 * x21;
					let t646 = x4 + t645;
					let t647 = splat(6u32);
					let t648 = words2(t646);
					stj_u32(live, t647, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649: R<2> = lo(x7);
					let t650 = x21 + t9;
					let t651 = t52 * t650;
					let t652 = x4 + t651;
					let t653 = words2(t652);
					stj_u32(live, t649, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = x21 + t10;
					let t655 = t52 * t654;
					let t656 = x4 + t655;
					let t657 = words2(t656);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658 = splat(3u32);
					let t659 = x21 + t658;
					let t660 = t52 * t659;
					let t661 = x4 + t660;
					let t662 = splat(255u32);
					let t663 = words2(t661);
					stj_u32(live, t662, |j| (x1 as *mut u8).add(t663[j] as usize * 1));
					let t664 = x21 + t52;
					let t665 = t52 * t664;
					let t666 = x4 + t665;
					let t667 = words2(t666);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
					let t668 = splat(5u32);
					let t669 = x21 + t668;
					let t670 = t52 * t669;
					let t671 = x4 + t670;
					let t672 = words2(t671);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t672[j] as usize * 1));
					let t673 = x21 + t647;
					let t674 = t52 * t673;
					let t675 = x4 + t674;
					let t676 = words2(t675);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t676[j] as usize * 1));
					x74 = t8;
					x75 = 0u32;
					let mut t677 = live;
					loop {
						let t678 = splat(x75);
						let t679 = clt_r(t678, x20);
						t677 = t677 & t679;
						if !any(&t677) { break; }
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat64(((-1i32) as i64) as u64);
						let t682 = splat(x75);
						x76 = ica02a8d495f8552f(l, lid0, t677, x0, x5, x6, t680, t681, t682);
						let t683 = ceq_r(x76, t1);
						let t684 = t677 & t683;
						{
							res = bsl_r(t684, t56, res);
							live = live & !t684;
						}
						let t685 = t677 & live;
						if any(&t685) {
							let t686 = cat_w(lo(x76), Z2);
							x78 = i2afc7e395419e2b5(l, lid0, t685, x0, x5, t686, &mut x77);
							x79 = t8;
							let t687 = x21 + t56;
							let t688 = splat(4u32.wrapping_mul(x75));
							x80 = t687 + t688;
							let t689 = ceq_r(x78, t9);
							let t690 = t685 & t689;
							if any(&t690) {
								let t691: R<2>;
								let t692 = bits(&t690);
								if t692.count_ones() <= 2 {
									let t693 = words2(x4);
									let t694 = words2(x21);
									let t695 = words4(x77);
									let mut t696 = [0u32; 8];
									let mut t697 = t692;
									while t697 != 0 {
										let j = t697.trailing_zeros() as usize;
										t697 &= t697 - 1;
										let t698 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t693[j], t694[j], ((t695[8 + j] as u64) << 32 | t695[j] as u64) as i64);
										t696[j] = t698;
									}
									t691 = regs2(t696);
								} else {
									t691 = i54bcb1da4862f156(l, lid0, t690, x1, x4, x21, x77);
								}
								x81 = t691;
								let t699 = ceq_r(x81, t1);
								let t700 = t690 & t699;
								{
									res = bsl_r(t700, t647, res);
									live = live & !t700;
								}
								let t701 = t690 & live;
								if any(&t701) {
									x78 = bsl_r(t701, t10, x78);
									let t702 = x81 + t9;
									let t703 = t52 * t702;
									let t704 = x4 + t703;
									let t705 = ix_on(t701, t704);
									let t706 = ld_u32(x1 as *const u8, t705, 1);
									x79 = bsl_r(t701, t706, x79);
								}
							}
							let t707 = t685 & !t689;
							if any(&t707) {
								let t708 = ceq_r(x78, t647);
								let t709 = t707 & t708;
								{
									res = bsl_r(t709, t647, res);
									live = live & !t709;
								}
								let t710 = t707 & !t708;
								if any(&t710) {
									let t711 = ceq_r(x78, t8);
									let t712 = t710 & t711;
									{
										res = bsl_r(t712, t56, res);
										live = live & !t712;
									}
								}
							}
							let t713 = t685 & live;
							if any(&t713) {
								let t714 = splat(1u32.wrapping_shl(x75 as u32));
								let t715 = x74 | t714;
								x74 = bsl_r(t713, t715, x74);
								let t716 = t52 * x80;
								let t717 = x4 + t716;
								let t718 = words2(t717);
								stj_u32(t713, x78, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
								let t719 = x80 + t9;
								let t720 = t52 * t719;
								let t721 = x4 + t720;
								let t722 = words2(t721);
								stj_u32(t713, x79, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
								let t723: R<2> = lo(x77);
								let t724 = x80 + t10;
								let t725 = t52 * t724;
								let t726 = x4 + t725;
								let t727 = words2(t726);
								stj_u32(t713, t723, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
								let t728 = shr64(x77, 32u64 as u32);
								let t729: R<2> = lo(t728);
								let t730 = x80 + t658;
								let t731 = t52 * t730;
								let t732 = x4 + t731;
								let t733 = words2(t732);
								stj_u32(t713, t729, |j| (x1 as *mut u8).add(t733[j] as usize * 1));
							}
						}
						let t734 = t677 & live;
						let t735 = x75;
						x75 = x75.wrapping_add(1u32);
						t677 = t677 & live;
					}
					if any(&live) {
						let t736 = splat(7u32);
						let t737 = x21 + t736;
						let t738 = t52 * t737;
						let t739 = x4 + t738;
						let t740 = words2(t739);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
						let t741 = x4 + t82;
						let t742 = words2(t741);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t742[j] as usize * 1));
						res = bsl_r(live, t8, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ic5c78929f8acc955(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied776bcf0e71166d(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ic5ca0aa7741e77d0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 184);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 184);
		let t11 = i7cec9011636168fb(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `i128_of`.
pub(super) unsafe fn ic5cb638050d1e405(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn ic5cbd4689b2deec1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = ib65f5feda66aacbd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib65f5feda66aacbd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_stats`.
pub(super) unsafe fn ic5ce95876e6a5b0b(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z2; 7];
	let [mut x13, mut x14, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x7);
				let mut x7_j: u32 = t4[j];
				let t5 = words2(x8);
				let mut x8_j: u32 = t5[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t6 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x7);
				t7[j] = x7_j as u32;
				x7 = regs2(t7);
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x2i);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = lda_u32(t18, t1);
		let t20: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t21: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t22 = cat_w(lo(t20), lo(t21));
		let t23 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t22;
		let t24 = cat_w(lo(t23), hi(t23));
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t26: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t27 = cat_w(t25, t26);
		let t28 = t24 + t27;
		let t29 = lda_u32(t28, t1);
		let t30 = t19 * t29;
		let t31 = cge_r(x8, t30);
		t1 = t1 & t31;
		if !any(&t1) { break; }
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t38: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t43: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t48: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52 = t41 * t51;
		let t53 = x8 - t52;
		x8 = bsl_r(t1, t53, x8);
		let t54 = x7;
		x7 = x7 - t1;
	}
	let t55 = iota(x2i);
	let t56: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
	let t57: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t62: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 8];
	let mut t66y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t66x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(4 * r), t65[r]); }
	for j in 0..8 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0)), vld1q_u32(t66x.as_ptr().add(4))]);
	let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
	let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t73: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 8];
	let mut t77y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t77x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(4 * r), t76[r]); }
	for j in 0..8 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0)), vld1q_u32(t77x.as_ptr().add(4))]);
	let t78 = ceq_r(x7, t0);
	let mut t79 = Z2;
	let t80 = !t78;
	if any(&t78) {
		let t81: R<2>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 8];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t86 = id0f7700759e2e227(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = regs2(t83);
		} else {
			t81 = i59e1b4e9d550cef2(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = bsl_r(t78, t81, t79);
	}
	if any(&t80) {
		let t87: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
		let t88: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t93: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<2>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = words2(t96);
			let mut t100 = [0u32; 8];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = regs2(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = if7097fcf22841b78(l, lid0, t80, t103, t96);
		}
		t79 = bsl_r(t80, t97, t79);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105 = x10 + t104;
	let t106 = splat(1024u32);
	let t107 = t105 * t106;
	let t108 = clt_r(t107, x11);
	let mut t109 = Z2;
	let t110 = !t108;
	{
		let t111 = x10 + t104;
		let t112 = t111 * t106;
		t109 = bsl_r(t108, t112, t109);
	}
	{
		t109 = bsl_r(t110, x11, t109);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113 = x10 * t106;
	let t114 = iota(x4);
	x15 = t113 + t114;
	let mut t115 = live;
	loop {
		let t116 = clt_r(x15, x12);
		t115 = t115 & t116;
		if !any(&t115) { break; }
		let t117 = ceq_r(x7, t0);
		let mut t118 = Z4;
		let t119 = t115 & t117;
		let t120 = t115 & !t117;
		if any(&t119) {
			let t121 = i447eb7a72be9b80f(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = bsl_w(t119, t121, t118);
		}
		if any(&t120) {
			let t122: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
			let t123: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t128: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<4>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = words2(t131);
				let t135 = words2(x15);
				let t136 = words2(x9);
				let mut t137 = [0u32; 16];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					t137[j] = vgetq_lane_u32::<0>(t139[0]);
					t137[8 + j] = vgetq_lane_u32::<0>(t139[2]);
				}
				t132 = regs4(t137);
			} else {
				let t140 = splat64(x0 as usize as u64);
				t132 = i947fcedc5fa78b41(l, lid0, t120, t140, t131, x15, x9);
			}
			t118 = bsl_w(t120, t132, t118);
		}
		x16 = t118;
		let t141 = lt64s(x16, x13);
		let mut t142 = Z4;
		let t143 = t115 & t141;
		let t144 = t115 & !t141;
		{
			t142 = bsl_w(t143, x16, t142);
		}
		{
			t142 = bsl_w(t144, x13, t142);
		}
		x13 = bsl_w(t115, t142, x13);
		let t145 = lt64s(x14, x16);
		let mut t146 = Z4;
		let t147 = t115 & t145;
		let t148 = t115 & !t145;
		{
			t146 = bsl_w(t147, x16, t146);
		}
		{
			t146 = bsl_w(t148, x14, t146);
		}
		x14 = bsl_w(t115, t146, x14);
		let t149 = t115 & live;
		let t150 = splat(x5);
		x15 = x15 + t150;
	}
	x13 = i24871e9c6b1eb006(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i24871e9c6b1eb006(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t151 = cne_r(t114, t0);
		let t152 = live & t151;
		{
			live = live & !t152;
		}
		if any(&live) {
			let t153 = iota(x1i);
			let t154 = ix_on(live, t153);
			let t155 = ld_u64(x1b as *const u8, t154, 104);
			let t156 = ix_on(live, t153);
			let t157 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t156, 104);
			let t158 = splat(16u32.wrapping_mul(x3));
			let t159 = t157 + t158;
			let t160: R<2> = lo(t159);
			let t161 = t155 + cat_w(t160, Z2);
			sta_u64(t161, live, x13);
			let t162 = ix_on(live, t153);
			let t163 = ld_u64(x1b as *const u8, t162, 104);
			let t164 = ix_on(live, t153);
			let t165 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t164, 104);
			let t166 = splat(16u32.wrapping_mul(x3));
			let t167 = t165 + t166;
			let t168 = splat(8u32);
			let t169 = t167 + t168;
			let t170: R<2> = lo(t169);
			let t171 = t163 + cat_w(t170, Z2);
			sta_u64(t171, live, x14);
		}
	}
}

/// `cache_index_one`.
pub(super) unsafe fn ic5d8ae5b97cc6aea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = words2(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words2(x7);
				t11[j] = x7_j as u32;
				x7 = regs2(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13 = t12 * x7;
		let t14 = splat(x3);
		let t15 = t14 + t13;
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z2;
		let t19 = cne_r(t17, t18);
		t7 = t7 & t19;
		if !any(&t7) { break; }
		let t20 = splat(1u32);
		let t21 = x7 + t20;
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23 = t21 & t22;
		x7 = bsl_r(t7, t23, x7);
	}
	let t24 = splat(4u32);
	let t25 = t24 * x7;
	let t26 = splat(x3);
	let t27 = t26 + t25;
	let t28 = splat(x1);
	let t29 = words2(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_vput`.
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `seq_line`.
pub(super) unsafe fn ic63f7646e8e2e8e9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 184);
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
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 184);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 184);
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
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 184);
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
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 184);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 184);
		let t30 = t27 + t29;
		let t31 = clt_r(x1, t30);
		let mut t32 = Z2;
		let t33 = t24 & t31;
		let t34 = t24 & !t31;
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 184);
			let t37 = x1 - t36;
			t32 = bsl_r(t33, t37, t32);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 184);
			let t40 = x1 - t39;
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 184);
			let t43 = t40 - t42;
			t32 = bsl_r(t34, t43, t32);
		}
		t22 = bsl_r(t24, t32, t22);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 184);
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
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 184);
	let t55 = ceq_r(t54, t46);
	let mut t56 = Z2;
	let t57 = live & t55;
	let t58 = live & !t55;
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 184);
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
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 184);
		t56 = bsl_r(t58, t70, t56);
	}
	x4_20 = t56;
	let t71: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4_16[r], vdupq_n_s32(-7))));
	x4_24 = i9dc3d0eee19dc4fc(l, lid0, live, x0b, x0i, x1, t71, x2);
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

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn ic65a01c882b55ec6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic854225e04112459(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn ic69443f126937187(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `wave_head_size_inner`.
pub(super) unsafe fn ic6ddbb9628d49b48(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: u32 = 0;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = 0u32;
		x13 = 16u32;
		x14 = 0u32;
		let mut t11 = live;
		loop {
			let t12: R<2>;
			let t13 = bits(&t11);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 8];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x11);
					t14[j] = t16;
				}
				t12 = regs2(t14);
			} else {
				let t17 = ib088d4c63183690b(l, lid0, t11, x11);
				t12 = splat(t17);
			}
			let t18 = splat(x14);
			let t19 = clt_r(t18, t12);
			t11 = t11 & t19;
			if !any(&t11) { break; }
			let t20: R<2>;
			let t21 = bits(&t11);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x14, 3u32);
					t22[j] = t24;
				}
				t20 = regs2(t22);
			} else {
				let t25 = i42df9b8a8d868343(l, lid0, t11, x11, x14, 3u32);
				t20 = splat(t25);
			}
			let t26 = ix_on(t11, t20);
			let t27 = ld_u32(x11 as *const u8, t26, 1);
			let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t29 = splat(6u32);
			let t30 = ceq_r(t28, t29);
			let t31 = t30 & t11;
			if any(&t31) {
				let t32 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t33 = t11 & live;
			let t34 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		loop {
			if !(x13 < 2u32.wrapping_mul(x12)) { break; }
			x13 = x13.wrapping_mul(2u32);
		}
		let t35 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, 384u32.wrapping_add(16u32.wrapping_mul(x13)) as u64);
		if !(t35) {
			return;
		}
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x15.wrapping_add(320usize) as *mut u32).write_unaligned(x13);
		x16 = 0u32;
		loop {
			if !(x16 < 4u32.wrapping_mul(x13)) { break; }
			(x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t36 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
}

/// `ch_before`.
#[inline]
pub(super) unsafe fn ic715c7a72311d0df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = lt64s(x0, x2);
	let t1 = eq64(x0, x2);
	let t2 = lt64s(x1, x3);
	let t3 = t1 & t2;
	res = t0 | t3;
	return res;
}

/// `wv_head_col`.
pub(super) unsafe fn ic7349333e751275b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i5ea6efd146c1e7fe(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = i30c0c29a2cb8240f(l, lid0, t7, arg0, x1, x4, x6, x7, x5);
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words2(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i810d499c41928af9(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat(x9);
			t9 = ia1359a0fdae0f49b(l, lid0, t7, x8, t15);
		}
		let t16 = i03bb673b0967d51e(l, lid0, t7, t8.as_ptr(), t9);
		res = bsl_w(t7, t16, res);
		live = live & !t7;
	}
	if any(&live) {
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i3440cf059c1b5924(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = i92966c271da297b0(l, lid0, live, arg0, x2, x10, x3);
		let t27: R<4>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = regs4(t30);
		} else {
			t27 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat(x9);
			t34 = ia1359a0fdae0f49b(l, lid0, live, x8, t40);
		}
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t27);
			let t44 = words2(x7);
			let t45 = words2(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x1, t26.as_ptr(), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t48[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t48[2]);
			}
			t41 = regs4(t46);
		} else {
			let t49 = splat64(t26.as_ptr() as usize as u64);
			t41 = i93e420f144ec6cbe(l, lid0, live, x1, t49, t27, x6, x7, t34);
		}
		res = bsl_w(live, t41, res);
		live = live & !live;
	}
	res
}

/// `parts_get`.
#[inline]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `layer_entry`.
#[inline]
pub(super) unsafe fn ic74a0ba20f882411(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn ic7522f5274724e6c(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = t1 & live;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4 = clt_r(x0, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
		let t7 = splat(192u32);
		let t8 = t7 | t6;
		let t9 = splat(63u32);
		let t10 = x0 & t9;
		let t11 = t0 | t10;
		let t12: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vdupq_n_s32((8u32 & 31) as i32))));
		let t13 = t8 | t12;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t13, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15 = clt_r(x0, t14);
	let t16 = t15 & live;
	if any(&t16) {
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
		let t18 = splat(224u32);
		let t19 = t18 | t17;
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
		let t21 = splat(63u32);
		let t22 = t20 & t21;
		let t23 = t0 | t22;
		let t24: R<2> = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32((8u32 & 31) as i32))));
		let t25 = t19 | t24;
		let t26 = x0 & t21;
		let t27 = t0 | t26;
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((16u32 & 31) as i32))));
		let t29 = t25 | t28;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t29, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 3u32;
		return res;
	}
	let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
	let t31 = splat(240u32);
	let t32 = t31 | t30;
	let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t34 = splat(63u32);
	let t35 = t33 & t34;
	let t36 = t0 | t35;
	let t37: R<2> = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t38 = t32 | t37;
	let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
	let t40 = t39 & t34;
	let t41 = t0 | t40;
	let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32((16u32 & 31) as i32))));
	let t43 = t38 | t42;
	let t44 = x0 & t34;
	let t45 = t0 | t44;
	let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32((24u32 & 31) as i32))));
	let t47 = t43 | t46;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	res = 4u32;
	return res;
}

