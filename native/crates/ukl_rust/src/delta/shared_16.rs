//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cd_n`.
#[inline]
pub(super) unsafe fn i4ced0396fb2023ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wv_wave`.
pub(super) unsafe fn i4d09d2c046d1e3a3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = ic4722b9aa74024dd(l, lid0, live, t0, x1);
	let t2 = splat(20u32);
	let t3 = t1 + t2;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `probe_col`.
#[inline]
pub(super) unsafe fn i4d6c91b83dbac2f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i4d6d972c4caa7c28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i27dadecff22edf84(l, lid0, live, x1.wrapping_add(x3), x2);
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

/// `ic_data`.
#[inline]
pub(super) unsafe fn i4d701c88fb99c125(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `intern_place`.
pub(super) unsafe fn i4db7a8dd5bc3acdd(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		ife88ce0fc75013cc(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 56u32, x4.wrapping_add(x3));
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 40u32, x5.wrapping_add(x6));
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 32u32, x2.wrapping_add(x3));
}

/// `atom_hash`.
pub(super) unsafe fn i4dba60c571212b6a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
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
		let t3 = idfd99ab8a85b85a5(l, lid0, t2, x0, &mut x3, &mut x4);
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
						let t31 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t27[8 + j] as u64) << 32 | t27[j] as u64, (t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t32: u64 = t31;
						t29[j] = t32 as u32;
						t29[8 + j] = (t32 >> 32) as u32;
					}
					t25 = regs4(t29);
				} else {
					t25 = i0a4e63736ece0b4f(l, lid0, t24, x1, x2);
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
				let t45 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64, (t42[8 + j] as u64) << 32 | t42[j] as u64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t39 = regs4(t43);
		} else {
			t39 = i0a4e63736ece0b4f(l, lid0, t38, x1, x2);
		}
		x1 = bsl_w(t38, t39, x1);
	}
	let t47 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t47);
	return res;
}

/// `wv_xown`.
pub(super) unsafe fn i4dc901fefce0031e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i363b06b5ed58c25c(l, lid0, live, a1, x1);
	x2 = i2b9699e1792e407b(l, lid0, live, a0, t0);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x2, t1);
	let t3 = live & !t2;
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
				let t9 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a1, x1);
				t7[j] = t9;
			}
			t5 = regs2(t7);
		} else {
			let t10 = i0f1bf1c1546fc93c(l, lid0, t3, a1, x1);
			t5 = splat(t10);
		}
		let t11 = splat(2u32);
		let t12 = ceq_r(t5, t11);
		t4 = bsl_r(t3, t12, t4);
	}
	let t13 = splat(if ((a1.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 536870912u32) != 0u32 { u32::MAX } else { 0 });
	let t14 = t4 | t13;
	let t15 = live & !t14;
	let mut t16: R<2> = t14;
	if any(&t15) {
		let t17: R<2>;
		let t18 = bits(&t15);
		if t18.count_ones() <= 2 {
			let t19 = words2(x2);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i32782b651db07a7e(l, lid0, splat(u32::MAX), a0, x0.wrapping_add(40usize), t19[j]);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(a0 as usize as u64);
			t17 = ic7bc473933786b7b(l, lid0, t15, t23, x0.wrapping_add(40usize), x2);
		}
		let t24 = cne_r(t17, t1);
		t16 = bsl_r(t15, t24, t16);
	}
	res = t16;
	return res;
}

/// `wv_down`.
#[inline]
pub(super) unsafe fn i4de9470dc72e4c0a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	res = x0 != 6u32;
	return res;
}

/// `enc_region`.
pub(super) unsafe fn i4e0b5e16c8068612(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(x1);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x6);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2));
}

/// `rl`.
#[inline]
pub(super) unsafe fn i4e5e03d51a50f3d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i4e5e18e2fe9aab18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 208);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t9, 208);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t15, 208);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 208);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 208);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 208);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t30[j] as usize * 208));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t31, 208);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(208))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(208))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = ifc3ddf8ff6cedc77(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & !t40;
			let mut t42: R<2> = t40;
			if any(&t41) {
				let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(208))));
				let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(208))));
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				let t48 = i58ec481efeaec73f(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t42 = bsl_r(t41, t48, t42);
			}
			let t49 = t3 & t42;
			if any(&t49) {
				t14 = t14 | t49;
			}
			let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t50) {
				let t51 = ix_on(t50, t4);
				let t52 = ld_u64(x0b as *const u8, t51, 208);
				let t53 = ix_on(t50, t4);
				let t54 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t53, 208);
				let t55 = ix_on(t50, t4);
				let t56 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t55, 208);
				let t57 = i4acdddce3db3d6e6(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 208);
					i2d4adda9c378ce6a(l, lid0, t58, t60, 1u32);
					res = bsl_r(t58, x2, res);
					live = live & !t58;
				}
				let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t14[r])));
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 208);
					i8e87dac208265c16(l, lid0, t61, t63, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t64: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t64) {
			let mut t65 = t64;
			loop {
				let t66 = iota(x0i);
				let t67 = ix_on(t65, t66);
				let t68 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t67, 208);
				let t69 = ix_on(t65, t66);
				let t70 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t69, 208);
				let t71 = clt_r(t68, t70);
				t65 = t65 & t71;
				if !any(&t65) { break; }
				let mut t72 = Z2;
				let t73 = ix_on(t65, t66);
				let t74 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t73, 208);
				let t75 = splat(1u32);
				let t76 = ceq_r(t74, t75);
				let mut t77 = Z2;
				let t78 = t65 & t76;
				let t79 = t65 & !t76;
				if any(&t78) {
					let t80 = ix_on(t78, t66);
					let t81 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t80, 208);
					let t82 = ix_on(t78, t66);
					let t83 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t82, 208);
					let t84 = ix_on(t78, t66);
					let t85 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t84, 208);
					let t86: R<2>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = words4(t81);
						let t89 = words2(t83);
						let t90 = words2(t85);
						let mut t91 = [0u32; 8];
						let mut t92 = t87;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, 0u32, t89[j], t90[j]);
							t91[j] = t93;
						}
						t86 = regs2(t91);
					} else {
						t86 = i45359ba2581b44fa(l, lid0, t78, t81, 0u32, t83, t85);
					}
					t77 = bsl_r(t78, t86, t77);
				}
				if any(&t79) {
					let t94 = ix_on(t79, t66);
					let t95 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t94, 208);
					let t96 = splat(4u32);
					let t97 = ceq_r(t95, t96);
					let mut t98 = Z2;
					let t99 = t79 & t97;
					let t100 = t79 & !t97;
					if any(&t99) {
						let t101 = ix_on(t99, t66);
						let t102 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t101, 208);
						let t103: R<2>;
						let t104 = bits(&t99);
						if t104.count_ones() <= 2 {
							let t105 = words2(t102);
							let mut t106 = [0u32; 8];
							let mut t107 = t104;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t105[j]);
								t106[j] = t108;
							}
							t103 = regs2(t106);
						} else {
							let t109: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(208))));
							let t110: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(208))));
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x0b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							t103 = if3e458982472362b(l, lid0, t99, t113, t102);
						}
						t98 = bsl_r(t99, t103, t98);
					}
					if any(&t100) {
						let t114 = ix_on(t100, t66);
						let t115 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t114, 208);
						let t116 = splat(5u32);
						let t117 = ceq_r(t115, t116);
						let mut t118 = Z2;
						let t119 = t100 & t117;
						let t120 = t100 & !t117;
						if any(&t119) {
							let t121 = ix_on(t119, t66);
							let t122 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t121, 208);
							let t123 = ix_on(t119, t66);
							let t124 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t123, 208);
							let t125 = ix_on(t119, t66);
							let t126 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t125, 208);
							let t127: R<2> = lo(t126);
							let t128 = t124 + cat_w(t127, Z2);
							let t129 = ix_on(t119, t66);
							let t130 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t129, 208);
							let t131: R<4>;
							let t132 = bits(&t119);
							if t132.count_ones() <= 2 {
								let t133 = words4(t128);
								let t134 = words2(t130);
								let mut t135 = [0u32; 16];
								let mut t136 = t132;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as u64 as usize as *const u8, t134[j]);
									let t138: u64 = t137 as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t131 = regs4(t135);
							} else {
								t131 = i9429ea1a8ac414d9(l, lid0, t119, t128, t130);
							}
							let t139: R<2> = lo(t131);
							let t140 = t122 + t139;
							t118 = bsl_r(t119, t140, t118);
						}
						if any(&t120) {
							let t141 = ix_on(t120, t66);
							let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 208);
							t118 = bsl_r(t120, t142, t118);
						}
						t98 = bsl_r(t100, t118, t98);
					}
					t77 = bsl_r(t79, t98, t77);
				}
				x3 = t77;
				let t143 = ix_on(t65, t66);
				let t144 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t143, 208);
				let t145 = t144;
				let t146 = t144 + t75;
				let t147 = words2(t66);
				stj_u32(t65, t146, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t147[j] as usize * 208));
				let t148 = ix_on(t65, t66);
				let t149 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t148, 208);
				let t150 = clt_r(x3, t149);
				let t151 = ix_on(t65, t66);
				let t152 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t151, 208);
				let t153 = cge_r(x3, t152);
				let t154 = t150 | t153;
				let t155 = t65 & t154;
				if any(&t155) {
					t72 = t72 | t155;
				}
				let t156: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t65[r], live[r]), t72[r])));
				if any(&t156) {
					let t157 = ix_on(t156, t66);
					let t158 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t157, 208);
					let t159 = Z2;
					let t160 = ceq_r(t158, t159);
					let t161 = t156 & t160;
					let mut t162: R<2> = t160;
					if any(&t161) {
						let t163 = ix_on(t161, t66);
						let t164 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t163, 208);
						let t165: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(208))));
						let t166: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(208))));
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = ifc3ddf8ff6cedc77(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172 = cne_r(t170, t171);
						t162 = bsl_r(t161, t172, t162);
					}
					let t173 = t156 & t162;
					if any(&t173) {
						let t174 = ix_on(t173, t66);
						let t175 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t174, 208);
						let t176 = words2(t66);
						stj_u32(t173, t175, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t176[j] as usize * 208));
						t72 = t72 | t173;
					}
					let t177: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t156[r], live[r]), t72[r])));
					if any(&t177) {
						let t178 = ix_on(t177, t66);
						let t179 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t178, 208);
						let t180: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(208))));
						let t181: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(208))));
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						let t185 = ifc3ddf8ff6cedc77(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
						let t186 = splat(0i32 as u32);
						let t187 = cne_r(t185, t186);
						let t188 = t177 & !t187;
						let mut t189: R<2> = t187;
						if any(&t188) {
							let t190: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(208))));
							let t191: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(208))));
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64(x0b as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							let t195 = i58ec481efeaec73f(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = bsl_r(t188, t195, t189);
						}
						let t196 = t177 & t189;
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 208);
							i2d4adda9c378ce6a(l, lid0, t196, t198, 1u32);
							t72 = t72 | t196;
						}
						let t199: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t177[r], live[r]), t72[r])));
						if any(&t199) {
							let t200 = ix_on(t199, t66);
							let t201 = ld_u64(x0b as *const u8, t200, 208);
							let t202 = ix_on(t199, t66);
							let t203 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t202, 208);
							let t204 = ix_on(t199, t66);
							let t205 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t204, 208);
							let t206 = i4acdddce3db3d6e6(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207 = t199 & t206;
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 208);
								i2d4adda9c378ce6a(l, lid0, t207, t209, 1u32);
								res = bsl_r(t207, x3, res);
								live = live & !t207;
							}
							let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t199[r], live[r]), t72[r])));
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 208);
								i8e87dac208265c16(l, lid0, t210, t212, 1u32);
							}
						}
					}
				}
				t65 = t65 & live;
			}
			let t213: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t2[r])));
			if any(&t213) {
				let t214 = iota(x0i);
				let t215 = ix_on(t213, t214);
				let t216 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t215, 208);
				let t217 = splat(4294967295u32);
				let t218 = ceq_r(t216, t217);
				let t219 = t213 & t218;
				{
					res = bsl_r(t219, t217, res);
					live = live & !t219;
				}
				let t220: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t213[r], live[r]), t2[r])));
				if any(&t220) {
					let t221 = ix_on(t220, t214);
					let t222 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t221, 208);
					i7226f928743f31d4(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223 = t0 & live;
		t0 = t0 & live;
	}
	res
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

/// `i128_line`.
pub(super) unsafe fn i4e9a4694a0dd4863(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> [[u8; 16]; 8] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z4; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0: R<2> = lo(x0);
	x2 = cat_w(t0, Z2) * x1;
	let t1 = cat_w(lo(x0), Z2);
	let t2 = i384f727807f98c14(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = cat_w(lo(x0), Z2);
		t4 = bsl_w(t5, t7, t4);
	}
	{
		let t8 = splat64(0u64);
		t4 = bsl_w(t6, t8, t4);
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 8];
	let t12 = words4(x4_0);
	let t13 = words4(x4_8);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ch_recursive`.
#[inline]
pub(super) unsafe fn i4eb1e41acf9875fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x4 = idf71b49ab0a8f5b6(l, lid0, live, x0, x2, x3);
	res = ifbd215c5500f76d5(l, lid0, live, x0, x1, x2, x4, x4);
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn i4eeba803173490f2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `rg_bounds`.
pub(super) unsafe fn i4f5addee52ceceb1(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<4>, x3: &mut R<4>, x4: &mut R<4>) {
	let mut x5: i64 = 0;
	let mut x6: i64 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x5 = 9223372036854775808u64 as i64;
	x6 = 9223372036854775807u64 as i64;
	let mut t0 = Z2;
	let t1 = live & x1;
	let t2 = live & !x1;
	{
		t0 = bsl_r(t1, x0, t0);
	}
	{
		let t3 = splat(2u32);
		let t4 = ceq_r(x0, t3);
		let mut t5 = Z2;
		let t6 = t2 & t4;
		let t7 = t2 & !t4;
		{
			let t8 = splat(4u32);
			t5 = bsl_r(t6, t8, t5);
		}
		{
			let t9 = splat(3u32);
			let t10 = ceq_r(x0, t9);
			let mut t11 = Z2;
			let t12 = t7 & t10;
			let t13 = t7 & !t10;
			{
				let t14 = splat(5u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				let t15 = splat(4u32);
				let t16 = ceq_r(x0, t15);
				let mut t17 = Z2;
				let t18 = t13 & t16;
				let t19 = t13 & !t16;
				{
					t17 = bsl_r(t18, t3, t17);
				}
				{
					t17 = bsl_r(t19, t9, t17);
				}
				t11 = bsl_r(t13, t17, t11);
			}
			t5 = bsl_r(t7, t11, t5);
		}
		t0 = bsl_r(t2, t5, t0);
	}
	x7 = t0;
	let t20 = splat64(x5 as u64);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(live, t20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
	let t21 = splat64(x6 as u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t21, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
	let t22 = splat(2u32);
	let t23 = ceq_r(x7, t22);
	let t24 = live & t23;
	{
		let t25 = eq64(x2, splat64(x5 as u64));
		let t26 = t24 & t25;
		{
			let t27 = splat64(x6 as u64);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t26, t27, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
			let t28 = splat64(x5 as u64);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t26, t28, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		}
		let t29 = t24 & !t25;
		{
			let t30 = x2 - splat64(1i64 as u64);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t29, t30, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		}
	}
	let t31 = live & !t23;
	{
		let t32 = splat(3u32);
		let t33 = ceq_r(x7, t32);
		let t34 = t31 & t33;
		{
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t34, x2, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		}
		let t35 = t31 & !t33;
		{
			let t36 = splat(4u32);
			let t37 = ceq_r(x7, t36);
			let t38 = t35 & t37;
			{
				let t39 = eq64(x2, splat64(x6 as u64));
				let t40 = t38 & t39;
				{
					let t41 = splat64(x6 as u64);
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t40, t41, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
					let t42 = splat64(x5 as u64);
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t40, t42, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
				}
				let t43 = t38 & !t39;
				{
					let t44 = x2 + splat64(1i64 as u64);
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t43, t44, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
				}
			}
			let t45 = t35 & !t37;
			{
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t45, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
			}
		}
	}
}

/// `probe_of_words`.
pub(super) unsafe fn i4f7da1564dd5b663(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<2>, x2: *const u8, x3: R<2>, x4: R<2>) -> [[u8; 208]; 8] {
	let mut x5 = [[0u8; 208]; 8];
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = i4adc73ec7020fc0b(l, lid0, live, t0, x1);
	let t2 = words2(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, x4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words2(t3);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	x6 = 0u32;
	let mut t8 = live;
	loop {
		let t9 = splat(x6);
		let t10 = clt_r(t9, x4);
		t8 = t8 & t10;
		if !any(&t8) { break; }
		let t11 = ix_on(t8, t3);
		let t12 = ld_u64((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t11, 208);
		let t13 = t12 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		let t14 = words2(t3);
		stj_u64(t8, t13, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t14[j] as usize * 208));
		let t15 = t8 & live;
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `rec_a`.
#[inline]
pub(super) unsafe fn i4fb2673becf516c2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i4fb7f6b3b6655369(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ibddd6bdb488dd3d3(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `wv_px_code`.
pub(super) unsafe fn i4fbac0142d7a0b01(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = i41c38be3e37bfd23(l, lid0, live, x0, x3);
	x5 = i8b4ab68150035ed2(l, lid0, live, x0, t0, x4);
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

/// `intern_hash_inner`.
pub(super) unsafe fn i4fd944972e1602cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x14, mut x15] = [Z2; 2];
	let mut x17 = Z4;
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
		let t11 = i7f4ccdb4c2987d5b(l, lid0, live, arg0, arg1, arg2);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifcad5b58eb78c146(l, lid0, live, t12);
		let t14 = i32298452a094d025(l, lid0, live, t11.as_ptr(), t0);
		let t15 = Z2;
		x14 = t15;
		x15 = t15;
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t17, 56);
		let t19 = tst_r(t18, t18);
		let t20 = live & t19;
		if any(&t20) {
			let t21: R<4>;
			let t22 = bits(&t20);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t26 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t25);
					t23[j] = vgetq_lane_u32::<0>(t26[0]);
					t23[8 + j] = vgetq_lane_u32::<0>(t26[2]);
				}
				t21 = regs4(t23);
			} else {
				t21 = if13bdf5cd46a871b(l, lid0, t20, t14.as_ptr() as *const u8, 0u32);
			}
			let t27: R<2>;
			let t28 = bits(&t20);
			if t28.count_ones() <= 2 {
				let t29 = words4(t21);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t33 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t32, (t29[8 + j] as u64) << 32 | t29[j] as u64);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t27 = regs2(t30);
			} else {
				t27 = i3c61aab5cc6e7272(l, lid0, t20, t13.as_ptr(), t14.as_ptr() as *const u8, 0u32, t21);
			}
			x14 = bsl_r(t20, t27, x14);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(x14, t34);
			let t36 = t20 & t35;
			if any(&t36) {
				let t37 = ix_on(t36, t16);
				let t38 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t37, 56);
				let t39 = tst_r(t38, t38);
				let mut t40 = Z2;
				let t41 = t36 & t39;
				let t42 = t36 & !t39;
				{
					t40 = bsl_r(t41, t34, t40);
				}
				{
					let t43 = splat(4294967294u32);
					t40 = bsl_r(t42, t43, t40);
				}
				x14 = bsl_r(t36, t40, x14);
			}
		}
		let t44 = ix_on(live, t16);
		let t45 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t44, 56);
		let t46 = tst_r(t45, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48: R<4>;
			let t49 = bits(&t47);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t53 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t52);
					t50[j] = vgetq_lane_u32::<0>(t53[0]);
					t50[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t50);
			} else {
				t48 = if13bdf5cd46a871b(l, lid0, t47, (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t54: R<2>;
			let t55 = bits(&t47);
			if t55.count_ones() <= 2 {
				let t56 = words4(t48);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t60 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t59, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = regs2(t57);
			} else {
				t54 = i3c61aab5cc6e7272(l, lid0, t47, t13.as_ptr(), (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t48);
			}
			x15 = bsl_r(t47, t54, x15);
			let t61 = splat(4294967295u32);
			let t62 = ceq_r(x15, t61);
			let t63 = t47 & t62;
			{
				x15 = bsl_r(t63, t61, x15);
			}
		}
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t64 = splat64(t11.as_ptr() as usize as u64);
		x17 = icfb064eb423a1332(l, lid0, live, t64, t0);
		let t65 = cat_w(live, live);
		let t66 = x17 & t65;
		let t67 = splat64(x16 as usize as u64) + t66;
		sta_u32(t67, live, x14);
		let t68 = x17 + splat64(4u64);
		let t69 = cat_w(live, live);
		let t70 = t68 & t69;
		let t71 = splat64(x16 as usize as u64) + t70;
		sta_u32(t71, live, x15);
	}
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

/// `clif_rows_at`.
pub(super) unsafe fn i5017dbf7737d8b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i20806e5a1a1214f9(l, lid0, live, t4, x4, t5);
	x9 = id08793eb1f8b5ee0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `keys_of`.
pub(super) unsafe fn i506ec0c0a150216d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 216];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 216] = [0u8; 216];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = i20fd5c7dce12d036(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i0b6ba7e4077188ea(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i0b6ba7e4077188ea(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(0u32);
	x12 = 0u32;
	loop {
		if !(x12 < x3) { break; }
		let mut t18: bool = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
		if t18 {
			let t19 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x12);
			t18 = t19 == 32u32;
		}
		let t20: u32;
		if t18 {
			t20 = 1u32;
		} else {
			t20 = 0u32;
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t20));
		let t21 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t22: u32;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (3u32)) {
		t22 = x2;
	} else {
		t22 = 0u32;
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t22));
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 216]).read_unaligned();
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i5070ce2bae4a41ba(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13 as u32;
			}
			t7 = regs2(t11);
		} else {
			t7 = i3a9a1e2bf6fa96be(l, lid0, t4, t6, x1);
		}
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14 = ic1fca8baeddcb2ef(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x4_0 = ld_u64((t14.as_ptr() as *const u8) as *const u8, t16, 80);
		let t17 = addrs_w(x4_0, live);
		let t18 = ix_on(live, t15);
		x4_44 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 80);
		let t19 = ix_on(live, t15);
		let t20 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(64) as *const u8, t19, 80);
		x4_64 = tst_r(t20, t20);
		let mut t21 = Z2;
		let t22 = live & x3;
		let t23 = live & !x3;
		{
			let t24 = splat((-1i32) as u32);
			t21 = bsl_r(t22, t24, t21);
		}
		if any(&t23) {
			let mut t25 = Z2;
			let t26 = t23 & x4_64;
			let t27 = t23 & !x4_64;
			if any(&t26) {
				let t28 = x2 - x4_44;
				let t29: R<2>;
				let t30 = bits(&t26);
				if t30.count_ones() <= 2 {
					let t31 = words4(x4_0);
					let t32 = words2(t28);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = t35 as u32;
					}
					t29 = regs2(t33);
				} else {
					t29 = i3a9a1e2bf6fa96be(l, lid0, t26, x4_0, t28);
				}
				t25 = bsl_r(t26, t29, t25);
			}
			{
				let t36 = splat(1i32 as u32);
				t25 = bsl_r(t27, t36, t25);
			}
			t21 = bsl_r(t23, t25, t21);
		}
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `wn_vbytes`.
#[inline]
pub(super) unsafe fn i50901d385d309e0c(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = x0 + t0;
	let t2 = splat(8u32);
	let t3 = t2 * t1;
	let t4 = t2 + t3;
	res = t4 + t2;
	return res;
}

/// `consolidate_places_items_inner`.
pub(super) unsafe fn i509e9d25d753dd0f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6e833c30df1d3e1e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6e833c30df1d3e1e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_rwalk`.
pub(super) unsafe fn i50a908e1fd1f7085(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>, x5: bool) -> R<2> {
	let mut x16 = [[0u8; 208]; 8];
	let mut x30 = [[0u8; 208]; 8];
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x31, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z2; 28];
	let [mut x21, mut x32] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x6 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x7 = t6;
	let t7: R<2>;
	if x5 {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 144);
		let t10 = icbe997ebadc373c4(l, lid0, live, t9, x1);
		let t11 = splat(1u32);
		t7 = t10 - t11;
	} else {
		t7 = splat(4294967295u32);
	}
	x8 = t7;
	let t12 = splat(4294967295u32);
	let t13 = ceq_r(x6, t12);
	let t14 = live & t13;
	{
		res = bsl_r(t14, t6, res);
		live = live & !t14;
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 144);
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words4(t16);
			let t20 = words2(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = t23;
			}
			t17 = regs2(t21);
		} else {
			t17 = i781c451ddbdf025e(l, lid0, live, t16, x1);
		}
		let t24 = splat(2u32);
		let t25 = cne_r(t17, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = ix_on(t26, t0);
			let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 144);
			let t29: R<2>;
			let t30 = bits(&t26);
			if t30.count_ones() <= 2 {
				let t31 = words4(t28);
				let t32 = words2(x1);
				let mut t33 = [0u32; 8];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
					t33[j] = t35;
				}
				t29 = regs2(t33);
			} else {
				t29 = i781c451ddbdf025e(l, lid0, t26, t28, x1);
			}
			let t36 = ix_on(t26, t0);
			let t37 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t36, 144);
			let t38 = ix_on(t26, t0);
			let t39 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t38, 144);
			let t40 = ix_on(t26, t0);
			let t41 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t40, 144);
			let t42: R<2>;
			let t43 = bits(&t26);
			if t43.count_ones() <= 2 {
				let t44 = words4(t39);
				let t45 = words2(t41);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32);
					t46[j] = t48;
				}
				t42 = regs2(t46);
			} else {
				t42 = i3440cf059c1b5924(l, lid0, t26, t39, t41, t24);
			}
			let t49: R<2> = lo(t42);
			let t50 = t37 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t26);
			let t52: R<2>;
			let t53 = bits(&t26);
			if t53.count_ones() <= 2 {
				let t54 = words2(x6);
				let t55 = words2(t29);
				let t56 = words2(t51);
				let mut t57 = [0u32; 8];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t54[j], t55[j], t56[j] as i32);
					t57[j] = t59;
				}
				t52 = regs2(t57);
			} else {
				t52 = ic02c97219e108ff5(l, lid0, t26, x0b, x0i, x6, t29, t51);
			}
			x9 = t52;
			let t60 = ix_on(t26, t0);
			let t61 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t60, 144);
			let t62: R<2>;
			let t63 = bits(&t26);
			if t63.count_ones() <= 2 {
				let t64 = words4(t61);
				let t65 = words2(x6);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t69 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t68, t65[j]);
					t66[j] = t69;
				}
				t62 = regs2(t66);
			} else {
				t62 = i3c51d53918095f19(l, lid0, t26, t61, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x10 = t62;
			let t70 = ceq_r(x9, t12);
			let t71 = t26 & t70;
			if any(&t71) {
				let t72 = cne_r(x10, t12);
				let mut t73 = Z2;
				let t74 = t71 & t72;
				let t75 = t71 & !t72;
				if any(&t74) {
					let t76 = ifbe7a691a9b2c8a6(l, lid0, t74, x0b, x0i, x1, x10, x2, x3, x4, t6);
					t73 = bsl_r(t74, t76, t73);
				}
				{
					t73 = bsl_r(t75, t6, t73);
				}
				res = bsl_r(t71, t73, res);
				live = live & !t71;
			}
			let t77 = t26 & live;
			if any(&t77) {
				let t78 = ix_on(t77, t0);
				let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 144);
				let t80: R<2>;
				let t81 = bits(&t77);
				if t81.count_ones() <= 2 {
					let t82 = words4(t79);
					let t83 = words2(x1);
					let mut t84 = [0u32; 8];
					let mut t85 = t81;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t82[8 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
						t84[j] = t86;
					}
					t80 = regs2(t84);
				} else {
					t80 = i781c451ddbdf025e(l, lid0, t77, t79, x1);
				}
				let t87 = splat(4u32);
				x11 = ceq_r(t80, t87);
				let t88 = ix_on(t77, t0);
				let t89 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t88, 144);
				let t90: R<2>;
				let t91 = bits(&t77);
				if t91.count_ones() <= 2 {
					let t92 = words4(t89);
					let t93 = words2(x6);
					let mut t94 = [0u32; 8];
					let mut t95 = t91;
					while t95 != 0 {
						let j = t95.trailing_zeros() as usize;
						t95 &= t95 - 1;
						let t96 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8, t93[j], 2u32);
						t94[j] = t96;
					}
					t90 = regs2(t94);
				} else {
					t90 = iac98e9ce7091c25a(l, lid0, t77, t89, x6, 2u32);
				}
				x12 = t90;
				let t97 = ceq_r(x12, t12);
				let t98 = x11 & t97;
				let t99 = t77 & t98;
				{
					res = bsl_r(t99, t6, res);
					live = live & !t99;
				}
				let t100 = t77 & live;
				if any(&t100) {
					let mut t101 = Z2;
					let t102 = t100 & x11;
					let t103 = t100 & !x11;
					if any(&t102) {
						let t104 = ix_on(t102, t0);
						let t105 = ld_u64(x0b as *const u8, t104, 144);
						let t106: R<2>;
						let t107 = bits(&t102);
						if t107.count_ones() <= 2 {
							let t108 = words4(t105);
							let t109 = words2(x12);
							let mut t110 = [0u32; 8];
							let mut t111 = t107;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j]);
								t110[j] = vgetq_lane_u32::<0>(t112[0]);
							}
							t106 = regs2(t110);
						} else {
							t106 = icc4964c5f18c2c5d(l, lid0, t102, t105, x12);
						}
						t101 = bsl_r(t102, t106, t101);
					}
					{
						t101 = bsl_r(t103, t6, t101);
					}
					x13 = t101;
					let t113 = ix_on(t100, t0);
					let t114 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t113, 144);
					let t115: R<2>;
					let t116 = bits(&t100);
					if t116.count_ones() <= 2 {
						let t117 = words4(t114);
						let t118 = words2(x6);
						let mut t119 = [0u32; 8];
						let mut t120 = t116;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t122 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t121, t118[j]);
							t119[j] = t122;
						}
						t115 = regs2(t119);
					} else {
						t115 = i3c51d53918095f19(l, lid0, t100, t114, x0b.wrapping_add(40u64 as usize), x0i, x6);
					}
					x14 = t115;
					let t123 = ix_on(t100, t0);
					let t124 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t123, 144);
					let t125: R<2>;
					let t126 = bits(&t100);
					if t126.count_ones() <= 2 {
						let t127 = words4(t124);
						let t128 = words2(x1);
						let mut t129 = [0u32; 8];
						let mut t130 = t126;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t127[8 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t128[j]);
							t129[j] = t131;
						}
						t125 = regs2(t129);
					} else {
						t125 = i781c451ddbdf025e(l, lid0, t100, t124, x1);
					}
					let t132 = splat(3u32);
					let t133 = ceq_r(t125, t132);
					let t134 = t100 & t133;
					let mut t135: R<2> = t133;
					if any(&t134) {
						let t136 = ix_on(t134, t0);
						let t137 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t136, 144);
						let t138 = ix_on(t134, t0);
						let t139 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t138, 144);
						let t140 = ix_on(t134, t0);
						let t141 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t140, 144);
						let t142: R<2>;
						let t143 = bits(&t134);
						if t143.count_ones() <= 2 {
							let t144 = words4(t139);
							let t145 = words2(t141);
							let mut t146 = [0u32; 8];
							let mut t147 = t143;
							while t147 != 0 {
								let j = t147.trailing_zeros() as usize;
								t147 &= t147 - 1;
								let t148 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], 2u32);
								t146[j] = t148;
							}
							t142 = regs2(t146);
						} else {
							t142 = i3440cf059c1b5924(l, lid0, t134, t139, t141, t24);
						}
						let t149: R<2> = lo(t142);
						let t150 = t137 + cat_w(t149, Z2);
						let t151 = lda_u32(t150, t134);
						let t152 = splat(0i32 as u32);
						let t153: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t151[r]), vreinterpretq_s32_u32(t152[r]))));
						t135 = bsl_r(t134, t153, t135);
					}
					x15 = t135;
					let t154 = i49b36e43b46d1f24(l, lid0, t100, x0b, x0i, x1, x6, x9);
					let t155 = words2(t100);
					for j in 0..8 { if t155[j] != 0 { core::ptr::copy(((t154.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i17ac93473cdf83d6(l, lid0, t100, x0b, x0i, x16.as_mut_ptr() as *const u8, 0u32, x1, x6, x14);
					x17 = i4e5e18e2fe9aab18(l, lid0, t100, x16.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t100;
					loop {
						let t157 = cne_r(x17, t12);
						t156 = t156 & t157;
						if !any(&t156) { break; }
						let mut t158 = Z2;
						let t159 = t156 & x11;
						let mut t160: R<2> = x11;
						if any(&t159) {
							let t161 = cge_r(x17, x13);
							let t162 = t159 & !t161;
							let mut t163: R<2> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 144);
								let t166 = ifd16ebe0544f57d1(l, lid0, t162, t165, x12, x17);
								let t167 = !t166;
								t163 = bsl_r(t162, t167, t163);
							}
							t160 = bsl_r(t159, t163, t160);
						}
						let t168 = t156 & t160;
						if any(&t168) {
							t158 = t158 | t168;
						}
						let t169: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t156[r], live[r]), t158[r])));
						if any(&t169) {
							let t170 = i33f8c91a1eb3c7cb(l, lid0, t169, x0b, x0i, x1, x6, x9, x17);
							let t171 = !t170;
							let t172 = t169 & t171;
							if any(&t172) {
								t158 = t158 | t172;
							}
							let t173: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t169[r], live[r]), t158[r])));
							if any(&t173) {
								let t174 = cne_r(x14, t12);
								let t175 = t173 & t174;
								let mut t176: R<2> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 144);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 144);
									let t181 = i6afc06701884d507(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x6, x14, x9, x17, x15);
									let t182 = !t181;
									t176 = bsl_r(t175, t182, t176);
								}
								let t183 = t173 & t176;
								if any(&t183) {
									t158 = t158 | t183;
								}
								let t184: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t173[r], live[r]), t158[r])));
								if any(&t184) {
									let t185: R<2>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = words2(x1);
										let t188 = words2(x17);
										let t189 = words4(x3);
										let t190 = words2(x4);
										let t191 = words2(x7);
										let mut t192 = [0u32; 8];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = regs2(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = i6df27a93120f790b(l, lid0, t184, x0b, x0i, x1, x17, t195, x3, x4, x7);
									}
									x7 = bsl_r(t184, t185, x7);
									if x2 {
										res = bsl_r(t184, x7, res);
										live = live & !t184;
									}
								}
							}
						}
						let t196 = t156 & live;
						let t197 = i4e5e18e2fe9aab18(l, lid0, t196, x16.as_mut_ptr() as *const u8, 0u32);
						x17 = bsl_r(t196, t197, x17);
						t156 = t156 & live;
					}
					let t198 = t100 & live;
					if any(&t198) {
						let t199 = cne_r(x14, t12);
						let mut t200 = Z2;
						let t201 = t198 & t199;
						let t202 = t198 & !t199;
						if any(&t201) {
							let t203 = ifbe7a691a9b2c8a6(l, lid0, t201, x0b, x0i, x1, x14, x2, x3, x4, x7);
							t200 = bsl_r(t201, t203, t200);
						}
						{
							t200 = bsl_r(t202, x7, t200);
						}
						res = bsl_r(t198, t200, res);
						live = live & !t198;
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 144);
			let t206: R<2>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = words4(t205);
				let t209 = words2(x6);
				let mut t210 = [0u32; 8];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t213 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t208[8 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = regs2(t210);
			} else {
				t206 = i8ccf176cc15ae152(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x18 = t206;
			let t214 = cne_r(x18, t12);
			let t215 = live & t214;
			if any(&t215) {
				let t216: R<2>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = words2(x18);
					let mut t219 = [0u32; 8];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t222 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = regs2(t219);
				} else {
					t216 = ic481cca499dfd2b5(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x19 = t216;
				let t223: R<2>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = words2(x18);
					let mut t226 = [0u32; 8];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t229 = i37f9ef6056d9171c(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = regs2(t226);
				} else {
					t223 = ib0f6739f443623fd(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x20 = t223;
				let t230 = cge_r(x19, x20);
				let t231 = t215 & t230;
				{
					res = bsl_r(t231, t6, res);
					live = live & !t231;
				}
				let t232 = t215 & live;
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 144);
					let t235: R<4>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = words4(t234);
						let t238 = words2(x18);
						let mut t239 = [0u32; 16];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t242 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t237[8 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[8 + j] = (t243 >> 32) as u32;
						}
						t235 = regs4(t239);
					} else {
						t235 = i9931b0c52996f4ab(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x18);
					}
					x21 = t235;
					let t244 = addrs_w(x21, t232);
					x22 = x19;
					let mut t245 = t232;
					loop {
						let t246 = clt_r(x22, x20);
						t245 = t245 & t246;
						if !any(&t245) { break; }
						let mut t247 = Z2;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 144);
						let t250: R<4>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = words4(t249);
							let mut t253 = [0u32; 16];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t252[8 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[8 + j] = (t256 >> 32) as u32;
							}
							t250 = regs4(t253);
						} else {
							t250 = i2f5f39f1efc582e8(l, lid0, t245, t249);
						}
						i2d4adda9c378ce6a(l, lid0, t245, t250, 1u32);
						let t257 = i01db911baedbd7f4(l, lid0, t245, x0b, x0i, x1, x21, x22);
						let t258 = !t257;
						let t259 = t245 & t258;
						if any(&t259) {
							t247 = t247 | t259;
						}
						let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t245[r], live[r]), t247[r])));
						if any(&t260) {
							let t261: R<2>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = words4(x21);
								let t264 = words2(x22);
								let mut t265 = [0u32; 8];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t263[8 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = regs2(t265);
							} else {
								t261 = i3a9a1e2bf6fa96be(l, lid0, t260, x21, x22);
							}
							let t268: R<2>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = words2(x1);
								let t271 = words2(x22);
								let t272 = words2(t261);
								let t273 = words4(x3);
								let t274 = words2(x4);
								let t275 = words2(x7);
								let mut t276 = [0u32; 8];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t270[j], t271[j], t272[j] as i32, ((t273[8 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = regs2(t276);
							} else {
								t268 = i6df27a93120f790b(l, lid0, t260, x0b, x0i, x1, x22, t261, x3, x4, x7);
							}
							x7 = bsl_r(t260, t268, x7);
							if x2 {
								res = bsl_r(t260, x7, res);
								live = live & !t260;
							}
						}
						let t279 = t245 & live;
						let t280 = x22;
						x22 = x22 - t279;
						t245 = t245 & live;
					}
					let t281 = t232 & live;
					if any(&t281) {
						res = bsl_r(t281, x7, res);
						live = live & !t281;
					}
				}
			}
			if any(&live) {
				let t282: R<2>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 8];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t287 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = regs2(t284);
				} else {
					t282 = i12c99d22987b5cec(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288 = !t282;
				let t289 = live & t288;
				{
					res = bsl_r(t289, t6, res);
					live = live & !t289;
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 144);
					let t292: R<2>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = words4(t291);
						let t295 = words2(x6);
						let mut t296 = [0u32; 8];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t294[8 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = regs2(t296);
					} else {
						t292 = iac98e9ce7091c25a(l, lid0, live, t291, x6, 2u32);
					}
					x23 = bsl_r(live, t292, x23);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 144);
					let t301: R<2>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = words4(t300);
						let t304 = words2(x6);
						let mut t305 = [0u32; 8];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t303[8 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = regs2(t305);
					} else {
						t301 = iac98e9ce7091c25a(l, lid0, live, t300, x6, 3u32);
					}
					x24 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 144);
					let t310: R<2>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = words4(t309);
						let t313 = words2(x23);
						let mut t314 = [0u32; 8];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t312[8 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = regs2(t314);
					} else {
						t310 = icc4964c5f18c2c5d(l, lid0, live, t309, x23);
					}
					x25 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 144);
					let t319: R<2>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = words4(t318);
						let t322 = words2(x1);
						let mut t323 = [0u32; 8];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t321[8 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = regs2(t323);
					} else {
						t319 = i263e13c2604cb973(l, lid0, live, t318, x1);
					}
					let mut t326 = Z2;
					let t327 = live & t319;
					let t328 = live & !t319;
					{
						let t329 = splat((-1i32) as u32);
						t326 = bsl_r(t327, t329, t326);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = bsl_r(t328, t330, t326);
					}
					x26 = t326;
					let t331: R<2>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 8];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = i706233bc64b08379(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = regs2(t333);
					} else {
						t331 = ia3402c539226099e(l, lid0, live, x0b, x0i);
					}
					x27 = bsl_r(live, t331, x27);
					let t336: R<2>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = words2(x26);
						let t339 = words2(x27);
						let mut t340 = [0u32; 8];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t343 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = regs2(t340);
					} else {
						t336 = iec5fc59956099c79(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x26, x27);
					}
					x28 = t336;
					let t344: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
					let t345: R<2>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = words2(t344);
						let t348 = words2(x27);
						let mut t349 = [0u32; 8];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t352 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = regs2(t349);
					} else {
						t345 = iec5fc59956099c79(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x27);
					}
					x29 = t345;
					let t353 = ceq_r(x24, t12);
					let t354 = live & t353;
					if any(&t354) {
						let t355 = ceq_r(x23, t12);
						let t356 = !x29;
						let t357 = t355 | t356;
						let t358 = t354 & t357;
						{
							res = bsl_r(t358, t6, res);
							live = live & !t358;
						}
						let t359 = t354 & live;
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 144);
							let t362 = i4adc73ec7020fc0b(l, lid0, t359, t361, x23);
							let t363 = words2(t359);
							for j in 0..8 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x30.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x31 = i4e5e18e2fe9aab18(l, lid0, t359, x30.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365 = cne_r(x31, t12);
								t364 = t364 & t365;
								if !any(&t364) { break; }
								let mut t366 = Z2;
								let t367 = i5bd70c54a40bdaab(l, lid0, t364, x0b, x0i, x1, x6, x23, x31, x8);
								let t368 = !t367;
								let t369 = t364 & !t368;
								let mut t370: R<2> = t368;
								if any(&t369) {
									let t371 = i0014a771fc8fa07b(l, lid0, t369, x0b, x0i, x1, x6, x31, -1i32);
									let t372 = !t371;
									t370 = bsl_r(t369, t372, t370);
								}
								let t373 = t364 & t370;
								if any(&t373) {
									t366 = t366 | t373;
								}
								let t374: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t364[r], live[r]), t366[r])));
								if any(&t374) {
									let t375: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
									let t376 = i8f02b115408a3434(l, lid0, t374, x0b, x0i, x1, x6, x5, x31, t375, x23, x3, x4, x7);
									x7 = bsl_r(t374, t376, x7);
									let t377 = cgt_r(x7, t6);
									let t378: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t377[r])));
									let t379 = t374 & t378;
									{
										res = bsl_r(t379, x7, res);
										live = live & !t379;
									}
								}
								let t380 = t364 & live;
								let t381 = i4e5e18e2fe9aab18(l, lid0, t380, x30.as_mut_ptr() as *const u8, 0u32);
								x31 = bsl_r(t380, t381, x31);
								t364 = t364 & live;
							}
							let t382 = t359 & live;
							if any(&t382) {
								res = bsl_r(t382, x7, res);
								live = live & !t382;
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 144);
						let t385: R<4>;
						let t386 = bits(&live);
						if t386.count_ones() <= 2 {
							let t387 = words4(t384);
							let mut t388 = [0u32; 16];
							let mut t389 = t386;
							while t389 != 0 {
								let j = t389.trailing_zeros() as usize;
								t389 &= t389 - 1;
								let t390 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t387[8 + j] as u64) << 32 | t387[j] as u64) as usize as *const u8);
								let t391: u64 = t390 as usize as u64;
								t388[j] = t391 as u32;
								t388[8 + j] = (t391 >> 32) as u32;
							}
							t385 = regs4(t388);
						} else {
							t385 = i2f5f39f1efc582e8(l, lid0, live, t384);
						}
						x32 = t385;
						let t392 = addrs_w(x32, live);
						x33 = bsl_r(live, x25, x33);
						let mut t393 = Z2;
						let t394 = live & x28;
						let t395 = live & !x28;
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 144);
							let t398: R<2>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = words4(t397);
								let t401 = words2(x24);
								let mut t402 = [0u32; 8];
								let mut t403 = t399;
								while t403 != 0 {
									let j = t403.trailing_zeros() as usize;
									t403 &= t403 - 1;
									let t404 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t400[8 + j] as u64) << 32 | t400[j] as u64) as usize as *const u8, t401[j]);
									t402[j] = vgetq_lane_u32::<0>(t404[0]);
								}
								t398 = regs2(t402);
							} else {
								t398 = icc4964c5f18c2c5d(l, lid0, t394, t397, x24);
							}
							t393 = bsl_r(t394, t398, t393);
						}
						{
							t393 = bsl_r(t395, x25, t393);
						}
						x34 = bsl_r(live, t393, x34);
						let mut t405 = live;
						loop {
							let t406 = clt_r(x33, x34);
							t405 = t405 & t406;
							if !any(&t405) { break; }
							let mut t407 = Z2;
							i2d4adda9c378ce6a(l, lid0, t405, x32, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 144);
							let t410 = ifd16ebe0544f57d1(l, lid0, t405, t409, x24, x33);
							let t411 = !t410;
							let t412 = t405 & !t411;
							let mut t413: R<2> = t411;
							if any(&t412) {
								let t414 = i5bd70c54a40bdaab(l, lid0, t412, x0b, x0i, x1, x6, x24, x33, x8);
								let t415 = !t414;
								t413 = bsl_r(t412, t415, t413);
							}
							let t416 = t405 & !t413;
							let mut t417: R<2> = t413;
							if any(&t416) {
								let t418 = i0014a771fc8fa07b(l, lid0, t416, x0b, x0i, x1, x6, x33, 1i32);
								let t419 = !t418;
								t417 = bsl_r(t416, t419, t417);
							}
							let t420 = t405 & t417;
							if any(&t420) {
								t407 = t407 | t420;
							}
							let t421: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t405[r], live[r]), t407[r])));
							if any(&t421) {
								let t422 = i8f02b115408a3434(l, lid0, t421, x0b, x0i, x1, x6, x5, x33, x26, x24, x3, x4, x7);
								x7 = bsl_r(t421, t422, x7);
								let t423 = cgt_r(x7, t6);
								let t424: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t423[r])));
								let t425 = t421 & t424;
								{
									res = bsl_r(t425, x7, res);
									live = live & !t425;
								}
							}
							let t426 = t405 & live;
							let t427 = x33;
							x33 = x33 - t426;
							t405 = t405 & live;
						}
						if any(&live) {
							let t428 = ceq_r(x23, t12);
							let t429 = !x29;
							let t430 = t428 | t429;
							let t431 = live & t430;
							{
								res = bsl_r(t431, x7, res);
								live = live & !t431;
							}
							if any(&live) {
								x35 = bsl_r(live, x24, x35);
								let mut t432 = live;
								loop {
									let t433 = cne_r(x35, t12);
									let t434 = cne_r(x35, x23);
									let t435 = t433 & t434;
									t432 = t432 & t435;
									if !any(&t432) { break; }
									let t436 = ix_on(t432, t0);
									let t437 = ld_u64(x0b as *const u8, t436, 144);
									let t438 = ief9a5e5d927dcf60(l, lid0, t432, t437, x35);
									let t439 = iota(0u32);
									let t440 = ix_on(t432, t439);
									let t441 = ld_u32((t438.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t440, 80);
									x35 = bsl_r(t432, t441, x35);
								}
								let t442 = ceq_r(x35, x23);
								let t443 = live & t442;
								if any(&t443) {
									x35 = x24;
									let mut t444 = t443;
									loop {
										let t445 = cne_r(x35, x23);
										t444 = t444 & t445;
										if !any(&t444) { break; }
										let mut t446 = Z2;
										let t447 = ix_on(t444, t0);
										let t448 = ld_u64(x0b as *const u8, t447, 144);
										let t449 = ief9a5e5d927dcf60(l, lid0, t444, t448, x35);
										x37 = 0u32;
										let t450: R<2>;
										let t451 = bits(&t444);
										if t451.count_ones() <= 2 {
											let mut t452 = [0u32; 8];
											let mut t453 = t451;
											while t453 != 0 {
												let j = t453.trailing_zeros() as usize;
												t453 &= t453 - 1;
												let t454: *const u8 = ((t449.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t455 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t454);
												t452[j] = t455;
											}
											t450 = regs2(t452);
										} else {
											t450 = i3236d08c000a06c2(l, lid0, t444, t449.as_ptr() as *const u8, 0u32);
										}
										x38 = t450;
										let mut t456 = t444;
										loop {
											let t457 = splat(x37);
											let t458 = clt_r(t457, x38);
											t456 = t456 & t458;
											if !any(&t456) { break; }
											let mut t459 = Z2;
											i2d4adda9c378ce6a(l, lid0, t456, x32, 1u32);
											let t460 = ix_on(t456, t0);
											let t461 = ld_u64(x0b as *const u8, t460, 144);
											let t462 = splat(x37);
											x39 = idab68e9c429e9cd7(l, lid0, t456, t461, t449.as_ptr() as *const u8, 0u32, t462);
											let t463 = ceq_r(x39, t12);
											let t464 = cge_r(x39, x25);
											let t465 = t463 | t464;
											let t466 = t456 & !t465;
											let mut t467: R<2> = t465;
											if any(&t466) {
												let t468 = ix_on(t466, t0);
												let t469 = ld_u64(x0b as *const u8, t468, 144);
												let t470 = iota(0u32);
												let t471 = ix_on(t466, t470);
												let t472 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t471, 80);
												let t473 = ifd16ebe0544f57d1(l, lid0, t466, t469, t472, x39);
												let t474 = !t473;
												t467 = bsl_r(t466, t474, t467);
											}
											let t475 = t456 & !t467;
											let mut t476: R<2> = t467;
											if any(&t475) {
												let t477 = i5bd70c54a40bdaab(l, lid0, t475, x0b, x0i, x1, x6, x23, x39, x8);
												let t478 = !t477;
												t476 = bsl_r(t475, t478, t476);
											}
											let t479 = t456 & !t476;
											let mut t480: R<2> = t476;
											if any(&t479) {
												let t481 = i0014a771fc8fa07b(l, lid0, t479, x0b, x0i, x1, x6, x39, -1i32);
												let t482 = !t481;
												t480 = bsl_r(t479, t482, t480);
											}
											let t483 = t456 & t480;
											if any(&t483) {
												t459 = t459 | t483;
											}
											let t484: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t456[r], live[r]), t459[r])));
											if any(&t484) {
												let t485: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
												let t486 = i8f02b115408a3434(l, lid0, t484, x0b, x0i, x1, x6, x5, x39, t485, x23, x3, x4, x7);
												x7 = bsl_r(t484, t486, x7);
												let t487 = cgt_r(x7, t6);
												let t488: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t487[r])));
												let t489 = t484 & t488;
												{
													res = bsl_r(t489, x7, res);
													live = live & !t489;
												}
											}
											let t490 = t456 & live;
											let t491 = x37;
											x37 = x37.wrapping_add(1u32);
											t456 = t456 & live;
										}
										let t492: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t444[r], live[r]), t446[r])));
										if any(&t492) {
											let t493 = iota(0u32);
											let t494 = ix_on(t492, t493);
											let t495 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t494, 80);
											x35 = bsl_r(t492, t495, x35);
										}
										let t496 = t444 & live;
										t444 = t444 & live;
									}
									let t497 = t443 & live;
									if any(&t497) {
										res = bsl_r(t497, x7, res);
										live = live & !t497;
									}
								}
								if any(&live) {
									x40 = 0u32;
									let mut t498 = live;
									loop {
										let t499 = splat(x40);
										let t500 = clt_r(t499, x25);
										t498 = t498 & t500;
										if !any(&t498) { break; }
										let mut t501 = Z2;
										i2d4adda9c378ce6a(l, lid0, t498, x32, 1u32);
										let t502 = ix_on(t498, t0);
										let t503 = ld_u64(x0b as *const u8, t502, 144);
										let t504 = splat(x40);
										let t505 = ifd16ebe0544f57d1(l, lid0, t498, t503, x23, t504);
										let t506 = !t505;
										let t507 = t498 & !t506;
										let mut t508: R<2> = t506;
										if any(&t507) {
											let t509 = ix_on(t507, t0);
											let t510 = ld_u64(x0b as *const u8, t509, 144);
											let t511 = splat(x40);
											let t512 = ifd16ebe0544f57d1(l, lid0, t507, t510, x24, t511);
											t508 = bsl_r(t507, t512, t508);
										}
										let t513 = t498 & !t508;
										let mut t514: R<2> = t508;
										if any(&t513) {
											let t515 = splat(x40);
											let t516 = i5bd70c54a40bdaab(l, lid0, t513, x0b, x0i, x1, x6, x23, t515, x8);
											let t517 = !t516;
											t514 = bsl_r(t513, t517, t514);
										}
										let t518 = t498 & !t514;
										let mut t519: R<2> = t514;
										if any(&t518) {
											let t520 = splat(x40);
											let t521 = i0014a771fc8fa07b(l, lid0, t518, x0b, x0i, x1, x6, t520, -1i32);
											let t522 = !t521;
											t519 = bsl_r(t518, t522, t519);
										}
										let t523 = t498 & t519;
										if any(&t523) {
											t501 = t501 | t523;
										}
										let t524: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t498[r], live[r]), t501[r])));
										if any(&t524) {
											let t525: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
											let t526 = splat(x40);
											let t527 = i8f02b115408a3434(l, lid0, t524, x0b, x0i, x1, x6, x5, t526, t525, x23, x3, x4, x7);
											x7 = bsl_r(t524, t527, x7);
											let t528 = cgt_r(x7, t6);
											let t529: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t528[r])));
											let t530 = t524 & t529;
											{
												res = bsl_r(t530, x7, res);
												live = live & !t530;
											}
										}
										let t531 = t498 & live;
										let t532 = x40;
										x40 = x40.wrapping_add(1u32);
										t498 = t498 & live;
									}
									if any(&live) {
										res = bsl_r(live, x7, res);
										live = live & !live;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `ukl_max`.
#[inline]
pub(super) unsafe fn i510e486e7e244b00(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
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

/// `src_item`.
pub(super) unsafe fn i5122907a8aee7c3b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5 = ief9a5e5d927dcf60(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 120);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25 = ceq_r(t24, t23);
		let t26 = t21 | t25;
		let t27 = t7 & t26;
		if any(&t27) {
			let t28 = cge_r(x1, x6);
			(*x3) = bsl_r(t27, t28, *x3);
			let mut t29 = Z2;
			let t30 = t27 & (*x3);
			let t31 = t27 & !(*x3);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<2>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = words4(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = regs2(t39);
				} else {
					t36 = ied1a1717c6a5b3c8(l, lid0, t30, t35);
				}
				let t42 = t36 + x1;
				let t43 = t42 - x6;
				let t44: R<4>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = words4(t33);
					let t47 = words2(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[2]);
					}
					t44 = regs4(t48);
				} else {
					let t51 = splat(1u32);
					t44 = iafb2cfadabd7f763(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<2> = lo(t44);
				t29 = bsl_r(t30, t52, t29);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55 = t54 + x1;
				t29 = bsl_r(t31, t55, t29);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t27, t29, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t56 = words2(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t27;
		}
		let t57 = t7 & live;
		if any(&t57) {
			let t58 = x6 + x7;
			x1 = x1 - t58;
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 120);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = ief9a5e5d927dcf60(l, lid0, t57, t60, t62);
			let t64 = words2(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65 = t7 & live;
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `ch_view_arity`.
pub(super) unsafe fn i513bcf6c9d7ca284(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `merge_segments_inner`.
pub(super) unsafe fn i51a9f8e161335280(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i205e1cb4f68ef3ae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn i51c0f7b2339507ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = i2336352a7e65214f(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	if93e2e75e4a8051e(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `ukl_ctz32`.
pub(super) unsafe fn i51df17bd0d2b48f5(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(32u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = t0 - x0;
		let t7 = x0 & t6;
		let t8: R<2> = R(core::array::from_fn(|r| vclzq_u32(t7[r])));
		let t9 = splat(31u32);
		let t10 = t9 - t8;
		t2 = bsl_r(t4, t10, t2);
	}
	res = t2;
	return res;
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn i51e5734f67d58c14(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> [u8; 144] {
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	let t0 = ic5019143fe5fb33d(l, lid0, live, arg0, x1, x2, x3, x4, x5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
	res = (t0.as_ptr() as *const [u8; 144]).read_unaligned();
	return res;
}

/// `text_ok`.
pub(super) unsafe fn i51fcfb813d3d8df5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i06ea902436709e22(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z2;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `consolidate_segments_items_n`.
pub(super) unsafe fn i5233f7820f650106(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

