//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_bloom_set`.
pub(super) unsafe fn i8d95ab4040a03559(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let [mut x4, mut x5, mut x6, mut x9] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 304);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t6, 40);
	x5 = i5845be1e213cca04(l, lid0, live, t7, x4);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t8, 304);
	x6 = id6a5a87afdb46d2f(l, lid0, live, t9);
	let t10 = ix_on(live, t5);
	let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t12, 304);
	let mut t14x = [0u32; 8];
	let mut t14y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
	for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
	let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
	x7 = i2fafd149ba1b8105(l, lid0, live, x2b.wrapping_add(232u64 as usize), x2i, t11, x5, t15);
	let t16 = splat64(0u64);
	let t17 = Z2;
	x8 = ic8a967ae038bc584(l, lid0, live, t16, t17, x7);
	let t18 = ix_on(live, t5);
	let t19 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t18, 40);
	let t20 = x4 * x6;
	let t21 = shr64(x7, 32u64 as u32);
	let t22: R<2> = lo(t21);
	let t23 = splat(1u32);
	let t24 = x6 - t23;
	let t25 = t22 & t24;
	let t26 = t20 + t25;
	x9 = i90030c83b6b4079c(l, lid0, live, x1, t19, x6, t26);
	let t27: R<2> = lo(x8);
	let t28 = icec81c4cac42541e(l, lid0, live, x1, x9, t27);
	let t29 = shr64(x8, 32u64 as u32);
	let t30: R<2> = lo(t29);
	let t31 = cne_r(t30, t17);
	let t32 = live & t31;
	{
		let t33 = shr64(x8, 32u64 as u32);
		let t34: R<2> = lo(t33);
		let t35 = icec81c4cac42541e(l, lid0, t32, x1.wrapping_add(4u64 as usize), x9, t34);
	}
}

/// `probe_of`.
pub(super) unsafe fn i8dc79eed13cdd884(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 200]; 8] {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i0cccb5e18f49bcb5(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `wv_rhead`.
pub(super) unsafe fn i8e04424586032415(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = iac98e9ce7091c25a(l, lid0, live, t2, x1, 4u32);
	let t4 = splat(4294967295u32);
	let t5 = cne_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 88);
		let t9: R<2>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let t12 = words2(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 2u32);
				t13[j] = t15;
			}
			t9 = regs2(t13);
		} else {
			t9 = iac98e9ce7091c25a(l, lid0, t6, t8, x1, 2u32);
		}
		res = bsl_r(t6, t9, res);
		live = live & !t6;
	}
	if any(&live) {
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t21 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t20);
				t18[j] = if t21 { u32::MAX } else { 0 };
			}
			t16 = regs2(t18);
		} else {
			t16 = i794d36bde36f8a6e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
		}
		let t22 = !t16;
		let t23 = live & t22;
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 88);
			let t26: R<2>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
					t30[j] = t32;
				}
				t26 = regs2(t30);
			} else {
				t26 = iac98e9ce7091c25a(l, lid0, t23, t25, x1, 3u32);
			}
			res = bsl_r(t23, t26, res);
			live = live & !t23;
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 88);
			let t35: R<2>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = words4(t34);
				let t38 = words2(x1);
				let t39 = words2(x2);
				let t40 = words2(x3);
				let mut t41 = [0u32; 8];
				let mut t42 = t36;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = id36ce466eb85d1b0(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], t39[j], t40[j] as i32);
					t41[j] = t43;
				}
				t35 = regs2(t41);
			} else {
				t35 = ibb919bbb73ddef64(l, lid0, live, t34, x1, x2, x3);
			}
			res = bsl_r(live, t35, res);
			live = live & !live;
		}
	}
	res
}

/// `reach`.
pub(super) unsafe fn i8e0c80718530827d(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = 1i32 != 0;
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x2 as u32;
	}
	let t1 = i59d2daca6a742d06(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t0);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `wave_head_settle_items_n`.
#[inline]
pub(super) unsafe fn i8e130cc70f0c6372(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i8e2182a05471c889(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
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
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `kill_rank`.
pub(super) unsafe fn i8e4fe1c72b7f27c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = regs2(t17);
			} else {
				t14 = i242d02716d9b09dc(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t20 = Z2;
		let t21 = t9 & t13;
		let t22 = t9 & !t13;
		{
			let t23 = splat(1u32);
			t20 = bsl_r(t21, t23, t20);
		}
		{
			let t24 = Z2;
			t20 = bsl_r(t22, t24, t20);
		}
		let t25 = x5 + t20;
		x5 = bsl_r(t9, t25, x5);
		let t26 = t9 & live;
		let t27 = splat(1u32);
		let t28 = x6 + t27;
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `drop_parts_header_items_n`.
#[inline]
pub(super) unsafe fn i8e80a719c2a1b05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i8e84bd9ea86c3364(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i176c03e5c862d92c(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = i26389103b56b3f6b(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `delta_unfold`.
#[inline]
pub(super) unsafe fn i8e87dac208265c16(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i1e5b5188ef48fa5e(l, lid0, t1, t2, t3);
	}
}

/// `wv_map_set`.
pub(super) unsafe fn i8ea100a0bb16ac77(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x4, x5b, x5i, x6);
	let t1 = splat(x9);
	x10 = t0 & t1;
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let mut t4 = Z2;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7 = t6 * x10;
		let t8: R<2> = lo(t7);
		x12 = t5 + cat_w(t8, Z2);
		let t9 = addrs_w(x12, t2);
		let t10 = t2 & x7;
		if any(&t10) {
			let t11: R<2>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let t13 = words4(x12);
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
				t11 = ib6e985dd9d3ad122(l, lid0, t10, x12);
			}
			x13 = t11;
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t18 = splat(7u32);
			let t19 = t17 & t18;
			let t20 = ceq_r(t19, x4);
			let t21 = t10 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = ia3ae33668004c107(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
				t22 = bsl_r(t21, t25, t22);
			}
			let t26 = t10 & t22;
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = words4(x12);
					let t29 = words2(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						id2b74a05461dc3bb(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					i6af184a55b33fc5a(l, lid0, t26, x12, x8);
				}
				live = live & !t26;
			}
		}
		let t31 = t2 & !x7;
		if any(&t31) {
			let t32 = Z2;
			x14 = ife9d57c6dc79fc4e(l, lid0, t31, x12, t32, x8);
			let t33 = splat(4294967295u32);
			let t34 = ceq_r(x14, t33);
			let t35 = t31 & t34;
			if any(&t35) {
				t4 = t4 | t35;
			}
			let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t4[r])));
			if any(&t36) {
				let t37 = ceq_r(x14, t32);
				let t38 = t36 & t37;
				{
					live = live & !t38;
				}
			}
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t4[r])));
		if any(&t39) {
			let t40 = splat(1u32);
			let t41 = x10 + t40;
			let t42 = splat(x9);
			let t43 = t41 & t42;
			x10 = bsl_r(t39, t43, x10);
		}
		let t44 = t2 & live;
		let t45 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = t2 & live;
	}
}

/// `enc_put`.
pub(super) unsafe fn i8ea6fdb270f5556f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg5: *const u8) -> R<2> {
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
	(x0.wrapping_add((x2.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(a0);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(a1);
	(x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(a2);
	(x0.wrapping_add((x2.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(a3);
	(x0.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(a4);
	(x0.wrapping_add((x2.wrapping_add(16u32).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(a5);
	(x0.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut i64).write_unaligned(a6);
	(x0.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(a7);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(48u32), 0u32, 0u32, 8u32);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(56u32), 0u32, 0u32, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x11, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x11);
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(48u32), t5[j], x9, 8u32);
			}
		} else {
			let t7 = splat(x2.wrapping_add(48u32));
			let t8 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t7, x11, t8, 8u32);
		}
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x9, 0u32, x4, x5, x6, x7);
			}
		} else {
			i4e0b5e16c8068612(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t11, res);
			live = live & !live;
		}
		if any(&live) {
			let t12 = splat(8u32.wrapping_mul(x9));
			let t13 = x11 + t12;
			let t14 = bits(&live);
			if t14.count_ones() <= 2 {
				let t15 = words2(t13);
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(56u32), t15[j], x10, 8u32);
				}
			} else {
				let t17 = splat(x2.wrapping_add(56u32));
				let t18 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t17, t13, t18, 8u32);
			}
			let t19 = bits(&live);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x10, 1u32, x4, x5, x6, x7);
				}
			} else {
				i4e0b5e16c8068612(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t21 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t21, res);
			live = live & !live;
		}
	}
	res
}

/// `claim`.
pub(super) unsafe fn i8eac44cf4742a1ab(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3 = x5 + t2;
		let t4 = splat(1u32);
		let t5 = t3 - t4;
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = t5 & t6;
		let t7: R<2> = lo(x6);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z2);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i232d6db3e563b71e(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = splat(x2);
			let t16 = x6 + t15;
			let t17 = splat64(x4 as usize as u64);
			x7 = ife9d57c6dc79fc4e(l, lid0, t14, t17, x5, t16);
			let t18 = ceq_r(x7, x5);
			let t19 = t14 & t18;
			{
				res = bsl_r(t19, x6, res);
				live = live & !t19;
			}
			let t20 = t14 & live;
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `layer_entries`.
pub(super) unsafe fn i8eb4362199b4fe16(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i8ec929c5516278a0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3beb80533c0f0d14(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3beb80533c0f0d14(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_choice`.
#[inline]
pub(super) unsafe fn i8ed4cd35410265be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = i5818e9d9f297462b(l, lid0, live, x0, x1);
	let t1 = ib4940f469f105292(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i3e465b6921b1ab87(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn i8ed4fdab4c5b9d61(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(228usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}

/// `wv_next`.
pub(super) unsafe fn i8ed70644e567f219(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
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
				let t10 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t3 = regs2(t8);
		} else {
			t3 = ib76dbaa90689c1a3(l, lid0, t2, x0, x2, x3);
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

/// `rr_nodes`.
#[inline]
pub(super) unsafe fn i8f20f1e01d651a90(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(32u64);
	let t1 = t0 + splat64(1u64.wrapping_mul(4u64));
	res = lda_u32(t1, live);
	return res;
}

/// `own_live`.
pub(super) unsafe fn i8f21f7a4087aa8cf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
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
		x5 = ib1e2701c2bff8491(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i33345a86d4d350b1(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn i8f2ae60dca81ca3a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if323043c5048612a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if323043c5048612a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ic_mask`.
pub(super) unsafe fn i8f3062660cf2841b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = splat(64u32);
		let t7 = cge_r(x0, t6);
		let mut t8 = Z4;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			let t11 = splat64(!0u64);
			t8 = bsl_w(t9, t11, t8);
		}
		{
			let t12: R<2> = lo(x0);
			let t13 = shlv64(splat64(1u64), t12);
			let t14 = t13 - splat64(1u64);
			t8 = bsl_w(t10, t14, t8);
		}
		t2 = bsl_w(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i8f41fb9dc06e62e3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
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
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i83c91bf0d058a1d6(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i7f37d605964808df(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `member_kill`.
pub(super) unsafe fn i8f60a55e66fe3d62(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = i155e2e3d3c310fd2(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2 = t1 + x2;
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = iafb2cfadabd7f763(l, lid0, live, t3, t2, t4);
		res = lo(t5);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = ic2cfa652d24348c0(l, lid0, live, t6, x2);
	let t8 = !t7;
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = regs2(t14);
		} else {
			t11 = i3cb15ad2945a3dbc(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t11[r]), vreinterpretq_s32_u32(t17[r]))));
		t10 = bsl_r(t9, t18, t10);
	}
	let t19 = live & t10;
	{
		let t20 = splat(4294967295u32);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i421c9594868c9f68(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = ida94bd79dcd43ac9(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x4, t25);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[r])));
				t27 = t27 & t28;
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = id82f446fd66e91d4(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<4>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = words2(x2);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[8 + j] = (t37 >> 32) as u32;
					}
					t31 = regs4(t34);
				} else {
					let t38 = splat(x6);
					t31 = i1c5ec8f209decd30(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = bsl_r(t27, t39, x5);
				let t40 = t27 & live;
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42 = t24 & x5;
			{
				res = bsl_r(t42, x4, res);
				live = live & !t42;
			}
			let t43 = t24 & live;
			x4 = ida94bd79dcd43ac9(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = t24 & live;
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = bsl_r(live, t44, res);
			live = live & !live;
		}
	}
	res
}

/// `sort_items`.
pub(super) unsafe fn i8faf6d0d241d70d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = icde757138290df19(l, lid0, live, x0);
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

/// `house_header_items_n`.
#[inline]
pub(super) unsafe fn i8fbfa98e84f40bab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_head_scan_inner`.
pub(super) unsafe fn i8ff08d93b61cde8c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x59: u32 = 0;
	let mut x63: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z2; 29];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z4; 5];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = ib088d4c63183690b(l, lid0, live, x15);
		let t11 = Z2;
		x20 = t11;
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i3155d5f1660c1e67(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t15 = i343a98448a0b0659(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t16 = splat(4294967295u32);
			let t17 = cne_r(t15, t16);
			let t18 = live & t17;
			let mut t19: R<2> = t17;
			if any(&t18) {
				let t20: R<2>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t20 = regs2(t22);
				} else {
					t20 = i55481fb557eee282(l, lid0, t18, x11, x14, x15, x23, x17);
				}
				t19 = bsl_r(t18, t20, t19);
			}
			let t25 = live & t19;
			{
				let t26 = x20;
				x20 = x20 - t25;
			}
			let t27 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t29 = id97af64fc56f8a79(l, lid0, live, t28);
		x24 = splat(t29);
		let t30 = cgt_r(x20, t11);
		let t31 = live & t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33 = x24 + x20;
			let t34 = splat(32u32);
			let t35 = t34 * t33;
			let t36 = splat(480u32);
			let t37 = t36 + t35;
			let t38 = cat_w(lo(t37), Z2);
			let t39 = i232d6db3e563b71e(l, lid0, t31, arg5, 14u32, t38);
			let t40 = !t39;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = live & t32;
		{
			live = live & !t41;
		}
		if any(&live) {
			x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t42: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t42 {
				t42 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t42 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t43 = Z2;
					let t44 = icc4d9245d95b658a(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t44) {
						t43 = t43 | live;
					}
					let t45: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t43[r])));
					if any(&t45) {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = bsl_r(t45, t46, x27);
						let t47: R<4>;
						let t48 = bits(&t45);
						if t48.count_ones() <= 2 {
							let mut t49 = [0u32; 16];
							let mut t50 = t48;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								let t51: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t52 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t51);
								let t53: u64 = t52 as usize as u64;
								t49[j] = t53 as u32;
								t49[8 + j] = (t53 >> 32) as u32;
							}
							t47 = regs4(t49);
						} else {
							let t54: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t55 = if760e5411abc21d8(l, lid0, t45, arg0, t54);
							t47 = splat64(t55 as usize as u64);
						}
						x29 = t47;
						let t56 = addrs_w(x29, t45);
						let t57: R<2>;
						let t58 = bits(&t45);
						if t58.count_ones() <= 2 {
							let t59 = words4(x29);
							let mut t60 = [0u32; 8];
							let mut t61 = t58;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
								t60[j] = if t62 { u32::MAX } else { 0 };
							}
							t57 = regs2(t60);
						} else {
							t57 = idf1bf0d3e4699a50(l, lid0, t45, x29);
						}
						let t63 = t45 & t57;
						{
							let t64 = x29 + splat64(332u64);
							let t65: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add(332u64 as u64 as usize));
							let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
							let t67 = x26 + t66;
							x26 = bsl_r(t63, t67, x26);
						}
					}
					let t68 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t69 = live;
				loop {
					let t70: R<2>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x14);
							t72[j] = t74;
						}
						t70 = regs2(t72);
					} else {
						let t75 = i5970ec8cf571d498(l, lid0, t69, x14);
						t70 = splat(t75);
					}
					let t76 = splat(x30);
					let t77 = clt_r(t76, t70);
					t69 = t69 & t77;
					if !any(&t69) { break; }
					let t78: R<2>;
					let t79 = bits(&t69);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 8];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t80[j] = t82;
						}
						t78 = regs2(t80);
					} else {
						let t83 = i4e5e03d51a50f3d7(l, lid0, t69, x14, x30, 4u32);
						t78 = splat(t83);
					}
					x31 = t78;
					let t84 = splat(4294967295u32);
					let t85 = cne_r(x31, t84);
					let t86: R<2> = R(core::array::from_fn(|r| vshlq_u32(x31[r], vdupq_n_s32(-3))));
					let t87 = splat(x18);
					let t88 = ceq_r(t86, t87);
					let t89 = t85 & t88;
					let t90 = t69 & t89;
					let mut t91: R<2> = t89;
					if any(&t90) {
						let t92: R<2>;
						let t93 = bits(&t90);
						if t93.count_ones() <= 2 {
							let t94 = words2(x31);
							let mut t95 = [0u32; 8];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t94[j]);
								t95[j] = if t97 { u32::MAX } else { 0 };
							}
							t92 = regs2(t95);
						} else {
							let t98 = splat64(x14 as usize as u64);
							t92 = i8012ae76150c141c(l, lid0, t90, t98, x31);
						}
						t91 = bsl_r(t90, t92, t91);
					}
					let t99 = t69 & t91;
					if any(&t99) {
						let t100: R<2>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 8];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t102[j] = t104;
							}
							t100 = regs2(t102);
						} else {
							let t105 = i4e5e03d51a50f3d7(l, lid0, t99, x14, x30, 2u32);
							t100 = splat(t105);
						}
						let t106: R<2>;
						let t107 = bits(&t99);
						if t107.count_ones() <= 2 {
							let t108 = words2(t100);
							let mut t109 = [0u32; 8];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, t108[j]);
								t109[j] = t111;
							}
							t106 = regs2(t109);
						} else {
							let t112 = splat64(arg0 as usize as u64);
							t106 = if026991bc18d4f25(l, lid0, t99, t112, t100);
						}
						let t113 = x26 + t106;
						x26 = bsl_r(t99, t113, x26);
					}
					let t114 = t69 & live;
					let t115 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t116 = live & x27;
				if any(&t116) {
					let t117 = splat(16u32);
					x32 = t117;
					let mut t118 = t116;
					loop {
						let t119 = bits(&t118);
						if t119.count_ones() <= 2 {
							let mut t120 = t119;
							while t120 != 0 {
								let j = t120.trailing_zeros() as usize;
								t120 &= t120 - 1;
								let t121 = words2(x26);
								let mut x26_j: u32 = t121[j];
								let t122 = words2(x32);
								let mut x32_j: u32 = t122[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t123 = words2(x32);
								t123[j] = x32_j as u32;
								x32 = regs2(t123);
							}
							break;
						}
						let t124 = splat(2u32);
						let t125 = t124 * x26;
						let t126 = clt_r(x32, t125);
						t118 = t118 & t126;
						if !any(&t118) { break; }
						let t127 = x32 * t124;
						x32 = bsl_r(t118, t127, x32);
					}
					x33 = t11;
					let t128: R<2>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = words2(x32);
						let mut t131 = [0u32; 8];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = regs2(t131);
					} else {
						t128 = i74cc5bcae0ac2465(l, lid0, t116, x32);
					}
					let t134 = splat(4u32);
					let t135 = t128 + t134;
					let t136 = splat(160u32);
					x34 = t135 + t136;
					let t137: R<2>;
					let t138 = bits(&t116);
					if t138.count_ones() <= 2 {
						let mut t139 = [0u32; 8];
						let mut t140 = t138;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = i0c3917fae9733cd8(l, lid0, splat(u32::MAX), x11);
							t139[j] = t141;
						}
						t137 = regs2(t139);
					} else {
						let t142 = i0c3917fae9733cd8(l, lid0, t116, x11);
						t137 = splat(t142);
					}
					x35 = t137;
					x36 = 0u32;
					let mut t143 = t116;
					loop {
						let t144 = splat(x36);
						let t145 = clt_r(t144, x35);
						t143 = t143 & t145;
						if !any(&t143) { break; }
						let mut t146 = Z2;
						let t147: R<2>;
						let t148 = bits(&t143);
						if t148.count_ones() <= 2 {
							let mut t149 = [0u32; 8];
							let mut t150 = t148;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = ifc2dc792248371e5(l, lid0, splat(u32::MAX), x11, x36);
								t149[j] = t151;
							}
							t147 = regs2(t149);
						} else {
							let t152 = ifc2dc792248371e5(l, lid0, t143, x11, x36);
							t147 = splat(t152);
						}
						let t153: R<2>;
						let t154 = bits(&t143);
						if t154.count_ones() <= 2 {
							let t155 = words2(t147);
							let mut t156 = [0u32; 8];
							let mut t157 = t154;
							while t157 != 0 {
								let j = t157.trailing_zeros() as usize;
								t157 &= t157 - 1;
								let t158 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t155[j]);
								t156[j] = t158;
							}
							t153 = regs2(t156);
						} else {
							let t159 = splat64(x11 as usize as u64);
							t153 = i3235ebf0dfd9f4aa(l, lid0, t143, t159, t147);
						}
						let t160 = splat(24u32);
						let t161 = t153 + t160;
						let t162 = ix_on(t143, t161);
						x37 = ld_u32(x11 as *const u8, t162, 1);
						x38 = 1u32;
						let mut t163 = t143;
						loop {
							let t164 = splat(x38);
							let t165 = clt_r(t164, x37);
							t163 = t163 & t165;
							if !any(&t163) { break; }
							let mut t166 = Z2;
							let t167: R<2>;
							let t168 = bits(&t163);
							if t168.count_ones() <= 2 {
								let mut t169 = [0u32; 8];
								let mut t170 = t168;
								while t170 != 0 {
									let j = t170.trailing_zeros() as usize;
									t170 &= t170 - 1;
									let t171 = iee72b981b358870e(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t169[j] = vgetq_lane_u32::<0>(t171[0]);
								}
								t167 = regs2(t169);
							} else {
								t167 = iee72b981b358870e(l, lid0, t163, x11, x14, x18, x36, x38);
							}
							x39 = t167;
							let t172 = ceq_r(x39, t11);
							let t173 = t163 & !t172;
							let mut t174: R<2> = t172;
							if any(&t173) {
								let t175: R<2>;
								let t176 = bits(&t173);
								if t176.count_ones() <= 2 {
									let t177 = words2(x39);
									let mut t178 = [0u32; 8];
									let mut t179 = t176;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										let t180 = ibb38890e5d72d4af(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t177[j]);
										t178[j] = vgetq_lane_u32::<0>(t180[0]);
									}
									t175 = regs2(t178);
								} else {
									t175 = i499a6fae6da17f07(l, lid0, t173, x11, x14, x18, x36, x38, x39);
								}
								let t181 = !t175;
								t174 = bsl_r(t173, t181, t174);
							}
							let t182 = t163 & t174;
							if any(&t182) {
								t166 = t166 | t182;
							}
							let t183: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t163[r], live[r]), t166[r])));
							if any(&t183) {
								let t184 = splat(1u32);
								let t185 = x39 - t184;
								let t186 = splat(255u32);
								let t187 = t185 & t186;
								let t188 = splat(5u32);
								let t189 = t188 + t187;
								let t190 = ix_on(t183, t189);
								let t191 = arg1 as *const u32;
								let mut t192 = Z2;
								let t193 = words2(t190);
								t192 = ldj_u32(|j| t191.add(t193[j] as usize) as *const u8);
								let t194: R<4>;
								let t195 = bits(&t183);
								if t195.count_ones() <= 2 {
									let t196 = words2(t192);
									let mut t197 = [0u32; 16];
									let mut t198 = t195;
									while t198 != 0 {
										let j = t198.trailing_zeros() as usize;
										t198 &= t198 - 1;
										let t199 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t196[j]);
										let t200: u64 = t199 as usize as u64;
										t197[j] = t200 as u32;
										t197[8 + j] = (t200 >> 32) as u32;
									}
									t194 = regs4(t197);
								} else {
									let t201 = splat64(arg0 as usize as u64);
									t194 = i09ae6b003498f218(l, lid0, t183, t201, t192);
								}
								x40 = t194;
								let t202 = addrs_w(x40, t183);
								let t203: R<2>;
								let t204 = bits(&t183);
								if t204.count_ones() <= 2 {
									let t205 = words4(x40);
									let mut t206 = [0u32; 8];
									let mut t207 = t204;
									while t207 != 0 {
										let j = t207.trailing_zeros() as usize;
										t207 &= t207 - 1;
										let t208 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8);
										t206[j] = if t208 { u32::MAX } else { 0 };
									}
									t203 = regs2(t206);
								} else {
									t203 = idf1bf0d3e4699a50(l, lid0, t183, x40);
								}
								let mut t209 = Z2;
								let t210 = t183 & t203;
								let t211 = t183 & !t203;
								{
									let t212 = x40 + splat64(332u64);
									let t213: [usize; 8] = core::array::from_fn(|j| t202[j].wrapping_add(332u64 as u64 as usize));
									let t214 = ldj_u32(|j| (t213[j] as *const u8) as *const u8);
									t209 = bsl_r(t210, t214, t209);
								}
								{
									t209 = bsl_r(t211, t11, t209);
								}
								x41 = t209;
								x42 = t117;
								let mut t215 = t183;
								loop {
									let t216 = bits(&t215);
									if t216.count_ones() <= 2 {
										let mut t217 = t216;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = words2(x41);
											let mut x41_j: u32 = t218[j];
											let t219 = words2(x42);
											let mut x42_j: u32 = t219[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t220 = words2(x42);
											t220[j] = x42_j as u32;
											x42 = regs2(t220);
										}
										break;
									}
									let t221 = splat(2u32);
									let t222 = t221 * x41;
									let t223 = clt_r(x42, t222);
									t215 = t215 & t223;
									if !any(&t215) { break; }
									let t224 = x42 * t221;
									x42 = bsl_r(t215, t224, x42);
								}
								let t225 = x33;
								x33 = x33 - t183;
								let t226 = x42 + x41;
								let t227 = t134 * t226;
								let t228 = x34 + t227;
								x34 = bsl_r(t183, t228, x34);
							}
							let t229 = t163 & live;
							let t230 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t231 = t143 & live;
						let t232 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t233 = splat(8u32);
					let t234 = cgt_r(x33, t233);
					let t235 = t116 & t234;
					if any(&t235) {
						ie156a8186161e7b1(l, lid0, t235, x25, arg5, 5u32);
						live = live & !t235;
					}
					let t236 = t116 & live;
					if any(&t236) {
						let t237 = cat_w(lo(x34), Z2);
						let t238 = i232d6db3e563b71e(l, lid0, t236, arg5, 15u32, t237);
						let t239 = !t238;
						let t240 = t236 & t239;
						{
							live = live & !t240;
						}
						let t241 = t236 & live;
						if any(&t241) {
							let t242: R<4>;
							let t243 = bits(&t241);
							if t243.count_ones() <= 2 {
								let mut t244 = [0u32; 16];
								let mut t245 = t243;
								while t245 != 0 {
									let j = t245.trailing_zeros() as usize;
									t245 &= t245 - 1;
									let t246 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t247: u64 = t246 as usize as u64;
									t244[j] = t247 as u32;
									t244[8 + j] = (t247 >> 32) as u32;
								}
								t242 = regs4(t244);
							} else {
								let t248 = if760e5411abc21d8(l, lid0, t241, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t242 = splat64(t248 as usize as u64);
							}
							x43 = t242;
							let t249 = addrs_w(x43, t241);
							x44 = 0u32;
							let mut t250 = t241;
							loop {
								let t251 = splat(x44);
								let t252 = clt_r(t251, x32);
								t250 = t250 & t252;
								if !any(&t250) { break; }
								let t253 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t254: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t253, t250, t11);
								let t255 = t250 & live;
								let t256 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t257 = x43 + splat64(320u64);
							let t258: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t257, t241, x32);
							let t259: R<2>;
							let t260 = bits(&t241);
							if t260.count_ones() <= 2 {
								let t261 = words2(x32);
								let mut t262 = [0u32; 8];
								let mut t263 = t260;
								while t263 != 0 {
									let j = t263.trailing_zeros() as usize;
									t263 &= t263 - 1;
									let t264 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t261[j]);
									t262[j] = t264;
								}
								t259 = regs2(t262);
							} else {
								t259 = i74cc5bcae0ac2465(l, lid0, t241, x32);
							}
							let t265: R<2> = lo(t259);
							let t266 = x43 + cat_w(t265, Z2);
							sta_u32(t266, t241, x33);
							x45 = t11;
							let t267: R<2>;
							let t268 = bits(&t241);
							if t268.count_ones() <= 2 {
								let t269 = words2(x32);
								let mut t270 = [0u32; 8];
								let mut t271 = t268;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t269[j]);
									t270[j] = t272;
								}
								t267 = regs2(t270);
							} else {
								t267 = i74cc5bcae0ac2465(l, lid0, t241, x32);
							}
							let t273 = t267 + t134;
							x46 = t273 + t136;
							x47 = 0u32;
							let mut t274 = t241;
							loop {
								let t275 = splat(x47);
								let t276 = clt_r(t275, x35);
								t274 = t274 & t276;
								if !any(&t274) { break; }
								let mut t277 = Z2;
								let t278: R<2>;
								let t279 = bits(&t274);
								if t279.count_ones() <= 2 {
									let mut t280 = [0u32; 8];
									let mut t281 = t279;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = ifc2dc792248371e5(l, lid0, splat(u32::MAX), x11, x47);
										t280[j] = t282;
									}
									t278 = regs2(t280);
								} else {
									let t283 = ifc2dc792248371e5(l, lid0, t274, x11, x47);
									t278 = splat(t283);
								}
								let t284: R<2>;
								let t285 = bits(&t274);
								if t285.count_ones() <= 2 {
									let t286 = words2(t278);
									let mut t287 = [0u32; 8];
									let mut t288 = t285;
									while t288 != 0 {
										let j = t288.trailing_zeros() as usize;
										t288 &= t288 - 1;
										let t289 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t286[j]);
										t287[j] = t289;
									}
									t284 = regs2(t287);
								} else {
									let t290 = splat64(x11 as usize as u64);
									t284 = i3235ebf0dfd9f4aa(l, lid0, t274, t290, t278);
								}
								let t291 = splat(24u32);
								let t292 = t284 + t291;
								let t293 = ix_on(t274, t292);
								x48 = ld_u32(x11 as *const u8, t293, 1);
								x49 = 1u32;
								let mut t294 = t274;
								loop {
									let t295 = splat(x49);
									let t296 = clt_r(t295, x48);
									t294 = t294 & t296;
									if !any(&t294) { break; }
									let mut t297 = Z2;
									let t298: R<2>;
									let t299 = bits(&t294);
									if t299.count_ones() <= 2 {
										let mut t300 = [0u32; 8];
										let mut t301 = t299;
										while t301 != 0 {
											let j = t301.trailing_zeros() as usize;
											t301 &= t301 - 1;
											let t302 = iee72b981b358870e(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t300[j] = vgetq_lane_u32::<0>(t302[0]);
										}
										t298 = regs2(t300);
									} else {
										t298 = iee72b981b358870e(l, lid0, t294, x11, x14, x18, x47, x49);
									}
									x50 = t298;
									let t303 = ceq_r(x50, t11);
									let t304 = t294 & !t303;
									let mut t305: R<2> = t303;
									if any(&t304) {
										let t306: R<2>;
										let t307 = bits(&t304);
										if t307.count_ones() <= 2 {
											let t308 = words2(x50);
											let mut t309 = [0u32; 8];
											let mut t310 = t307;
											while t310 != 0 {
												let j = t310.trailing_zeros() as usize;
												t310 &= t310 - 1;
												let t311 = ibb38890e5d72d4af(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t308[j]);
												t309[j] = vgetq_lane_u32::<0>(t311[0]);
											}
											t306 = regs2(t309);
										} else {
											t306 = i499a6fae6da17f07(l, lid0, t304, x11, x14, x18, x47, x49, x50);
										}
										let t312 = !t306;
										t305 = bsl_r(t304, t312, t305);
									}
									let t313 = t294 & t305;
									if any(&t313) {
										t297 = t297 | t313;
									}
									let t314: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t294[r], live[r]), t297[r])));
									if any(&t314) {
										let t315 = splat(1u32);
										let t316 = x50 - t315;
										let t317 = splat(255u32);
										x51 = t316 & t317;
										let t318: R<2>;
										let t319 = bits(&t314);
										if t319.count_ones() <= 2 {
											let t320 = words2(x32);
											let mut t321 = [0u32; 8];
											let mut t322 = t319;
											while t322 != 0 {
												let j = t322.trailing_zeros() as usize;
												t322 &= t322 - 1;
												let t323 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t320[j]);
												t321[j] = t323;
											}
											t318 = regs2(t321);
										} else {
											t318 = i74cc5bcae0ac2465(l, lid0, t314, x32);
										}
										let t324 = t318 + t134;
										let t325 = splat(20u32);
										let t326 = t325 * x45;
										x52 = t324 + t326;
										let t327 = splat(5u32);
										let t328 = t327 + x51;
										let t329 = ix_on(t314, t328);
										let t330 = arg1 as *const u32;
										let mut t331 = Z2;
										let t332 = words2(t329);
										t331 = ldj_u32(|j| t330.add(t332[j] as usize) as *const u8);
										let t333: R<4>;
										let t334 = bits(&t314);
										if t334.count_ones() <= 2 {
											let t335 = words2(t331);
											let mut t336 = [0u32; 16];
											let mut t337 = t334;
											while t337 != 0 {
												let j = t337.trailing_zeros() as usize;
												t337 &= t337 - 1;
												let t338 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t335[j]);
												let t339: u64 = t338 as usize as u64;
												t336[j] = t339 as u32;
												t336[8 + j] = (t339 >> 32) as u32;
											}
											t333 = regs4(t336);
										} else {
											let t340 = splat64(arg0 as usize as u64);
											t333 = i09ae6b003498f218(l, lid0, t314, t340, t331);
										}
										x53 = t333;
										let t341 = addrs_w(x53, t314);
										let t342: R<2>;
										let t343 = bits(&t314);
										if t343.count_ones() <= 2 {
											let t344 = words4(x53);
											let mut t345 = [0u32; 8];
											let mut t346 = t343;
											while t346 != 0 {
												let j = t346.trailing_zeros() as usize;
												t346 &= t346 - 1;
												let t347 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t344[8 + j] as u64) << 32 | t344[j] as u64) as usize as *const u8);
												t345[j] = if t347 { u32::MAX } else { 0 };
											}
											t342 = regs2(t345);
										} else {
											t342 = idf1bf0d3e4699a50(l, lid0, t314, x53);
										}
										let mut t348 = Z2;
										let t349 = t314 & t342;
										let t350 = t314 & !t342;
										{
											let t351 = x53 + splat64(332u64);
											let t352: [usize; 8] = core::array::from_fn(|j| t341[j].wrapping_add(332u64 as u64 as usize));
											let t353 = ldj_u32(|j| (t352[j] as *const u8) as *const u8);
											t348 = bsl_r(t349, t353, t348);
										}
										{
											t348 = bsl_r(t350, t11, t348);
										}
										x54 = t348;
										x55 = t117;
										let mut t354 = t314;
										loop {
											let t355 = bits(&t354);
											if t355.count_ones() <= 2 {
												let mut t356 = t355;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = words2(x54);
													let mut x54_j: u32 = t357[j];
													let t358 = words2(x55);
													let mut x55_j: u32 = t358[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t359 = words2(x55);
													t359[j] = x55_j as u32;
													x55 = regs2(t359);
												}
												break;
											}
											let t360 = splat(2u32);
											let t361 = t360 * x54;
											let t362 = clt_r(x55, t361);
											t354 = t354 & t362;
											if !any(&t354) { break; }
											let t363 = x55 * t360;
											x55 = bsl_r(t354, t363, x55);
										}
										let t364 = x52 + t11;
										let t365: R<2> = lo(t364);
										let t366 = x43 + cat_w(t365, Z2);
										sta_u32(t366, t314, x51);
										let t367 = x50 - t315;
										let t368: R<2> = R(core::array::from_fn(|r| vshlq_u32(t367[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
										let t369 = x52 + t134;
										let t370: R<2> = lo(t369);
										let t371 = x43 + cat_w(t370, Z2);
										sta_u32(t371, t314, t368);
										let t372 = x52 + t233;
										let t373: R<2> = lo(t372);
										let t374 = x43 + cat_w(t373, Z2);
										sta_u32(t374, t314, x55);
										let t375 = splat(12u32);
										let t376 = x52 + t375;
										let t377: R<2> = lo(t376);
										let t378 = x43 + cat_w(t377, Z2);
										sta_u32(t378, t314, x46);
										let t379 = t134 * x55;
										let t380 = x46 + t379;
										let t381 = x52 + t117;
										let t382: R<2> = lo(t381);
										let t383 = x43 + cat_w(t382, Z2);
										sta_u32(t383, t314, t380);
										x56 = 0u32;
										let mut t384 = t314;
										loop {
											let t385 = splat(x56);
											let t386 = clt_r(t385, x55);
											t384 = t384 & t386;
											if !any(&t384) { break; }
											let t387 = splat(4u32.wrapping_mul(x56));
											let t388 = x46 + t387;
											let t389: R<2> = lo(t388);
											let t390 = x43 + cat_w(t389, Z2);
											sta_u32(t390, t384, t11);
											let t391 = t384 & live;
											let t392 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t393 = x55 + x54;
										let t394 = t134 * t393;
										let t395 = x46 + t394;
										x46 = bsl_r(t314, t395, x46);
										let t396 = x45;
										x45 = x45 - t314;
									}
									let t397 = t294 & live;
									let t398 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t399 = t274 & live;
								let t400 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t401 = bits(&t241);
							if t401 != 0 {
							    let j = 31 - t401.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t402 = live;
				loop {
					let t403 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t402 = t402 & t403;
					if !any(&t402) { break; }
					let mut t404 = Z2;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = i4cde91fa466c3307(l, lid0, t402, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x59, x17, x18);
						let t405 = splat(4294967295u32);
						let t406 = cne_r(x60, t405);
						let t407 = t402 & t406;
						let mut t408: R<2> = t406;
						if any(&t407) {
							let t409: R<2>;
							let t410 = bits(&t407);
							if t410.count_ones() <= 2 {
								let mut t411 = [0u32; 8];
								let mut t412 = t410;
								while t412 != 0 {
									let j = t412.trailing_zeros() as usize;
									t412 &= t412 - 1;
									let t413 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t411[j] = vgetq_lane_u32::<0>(t413[0]);
								}
								t409 = regs2(t411);
							} else {
								t409 = i32dd34eb1ed10d30(l, lid0, t407, x11, x14, x15, x59, x17);
							}
							let t414 = splat(x57);
							let t415 = ceq_r(t409, t414);
							t408 = bsl_r(t407, t415, t408);
						}
						let t416 = t402 & t408;
						if any(&t416) {
							let t417: R<2>;
							let t418 = bits(&t416);
							if t418.count_ones() <= 2 {
								let t419 = words2(x60);
								let mut t420 = [0u32; 8];
								let mut t421 = t418;
								while t421 != 0 {
									let j = t421.trailing_zeros() as usize;
									t421 &= t421 - 1;
									let t422 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t419[j]);
									t420[j] = t422;
								}
								t417 = regs2(t420);
							} else {
								t417 = i0fa3f854973ec0ad(l, lid0, t416, x16, x60);
							}
							let t423 = x58 + t417;
							x58 = bsl_r(t416, t423, x58);
						}
						let t424 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t425 = ceq_r(x58, t11);
					let t426 = t402 & t425;
					if any(&t426) {
						t404 = t404 | t426;
					}
					let t427: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t402[r], live[r]), t404[r])));
					if any(&t427) {
						let t428: R<4>;
						let t429 = bits(&t427);
						if t429.count_ones() <= 2 {
							let mut t430 = [0u32; 16];
							let mut t431 = t429;
							while t431 != 0 {
								let j = t431.trailing_zeros() as usize;
								t431 &= t431 - 1;
								let t432: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t433 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t432);
								let t434: u64 = t433 as usize as u64;
								t430[j] = t434 as u32;
								t430[8 + j] = (t434 >> 32) as u32;
							}
							t428 = regs4(t430);
						} else {
							let t435: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t436 = if760e5411abc21d8(l, lid0, t427, arg0, t435);
							t428 = splat64(t436 as usize as u64);
						}
						x61 = ifdd8b38b53c3bef1(l, lid0, t427, t428, x58);
						let t437 = splat(4294967295u32);
						let t438 = ceq_r(x61, t437);
						let mut t439 = Z2;
						let t440 = t427 & t438;
						let t441 = t427 & !t438;
						{
							let t442 = splat(268435455u32);
							t439 = bsl_r(t440, t442, t439);
						}
						{
							t439 = bsl_r(t441, x61, t439);
						}
						x62 = t439;
						x63 = 0u32;
						let mut t443 = t427;
						loop {
							let t444 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t443 = t443 & t444;
							if !any(&t443) { break; }
							let mut t445 = Z2;
							x64 = i4cde91fa466c3307(l, lid0, t443, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x63, x17, x18);
							let t446 = ceq_r(x64, t437);
							let t447 = t443 & !t446;
							let mut t448: R<2> = t446;
							if any(&t447) {
								let t449: R<2>;
								let t450 = bits(&t447);
								if t450.count_ones() <= 2 {
									let mut t451 = [0u32; 8];
									let mut t452 = t450;
									while t452 != 0 {
										let j = t452.trailing_zeros() as usize;
										t452 &= t452 - 1;
										let t453 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t451[j] = vgetq_lane_u32::<0>(t453[0]);
									}
									t449 = regs2(t451);
								} else {
									t449 = i32dd34eb1ed10d30(l, lid0, t447, x11, x14, x15, x63, x17);
								}
								let t454 = splat(x57);
								let t455 = cne_r(t449, t454);
								t448 = bsl_r(t447, t455, t448);
							}
							let t456 = t443 & !t448;
							let mut t457: R<2> = t448;
							if any(&t456) {
								let t458: R<2>;
								let t459 = bits(&t456);
								if t459.count_ones() <= 2 {
									let t460 = words2(x64);
									let mut t461 = [0u32; 8];
									let mut t462 = t459;
									while t462 != 0 {
										let j = t462.trailing_zeros() as usize;
										t462 &= t462 - 1;
										let t463 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t460[j]);
										t461[j] = t463;
									}
									t458 = regs2(t461);
								} else {
									t458 = i0fa3f854973ec0ad(l, lid0, t456, x16, x64);
								}
								let t464 = ceq_r(t458, t11);
								t457 = bsl_r(t456, t464, t457);
							}
							let t465 = t443 & t457;
							if any(&t465) {
								t445 = t445 | t465;
							}
							let t466: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t443[r], live[r]), t445[r])));
							if any(&t466) {
								let t467 = splat(4u32);
								let t468 = t467 * x64;
								let t469 = splat(3u32);
								let t470 = t468 + t469;
								let t471 = t467 * t470;
								let t472 = splat(384u32);
								let t473 = t472 + t471;
								let t474 = words2(t473);
								stj_u32(t466, x62, |j| (x16 as *mut u8).add(t474[j] as usize * 1));
								let t475 = splat(268435455u32);
								let t476 = cne_r(x62, t475);
								let t477 = t466 & t476;
								if any(&t477) {
									let t478: R<2>;
									let t479 = bits(&t477);
									if t479.count_ones() <= 2 {
										let t480 = words2(x64);
										let mut t481 = [0u32; 8];
										let mut t482 = t479;
										while t482 != 0 {
											let j = t482.trailing_zeros() as usize;
											t482 &= t482 - 1;
											let t483 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t480[j]);
											t481[j] = t483;
										}
										t478 = regs2(t481);
									} else {
										t478 = i0fa3f854973ec0ad(l, lid0, t477, x16, x64);
									}
									let t484 = x62 + t478;
									x62 = bsl_r(t477, t484, x62);
									let t485: R<2>;
									let t486 = bits(&t477);
									if t486.count_ones() <= 2 {
										let t487 = words2(x64);
										let mut t488 = [0u32; 8];
										let mut t489 = t486;
										while t489 != 0 {
											let j = t489.trailing_zeros() as usize;
											t489 &= t489 - 1;
											let t490 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t487[j]);
											t488[j] = t490;
										}
										t485 = regs2(t488);
									} else {
										t485 = i0fa3f854973ec0ad(l, lid0, t477, x16, x64);
									}
									let t491: R<2> = lo(t485);
									let t492 = x22 + cat_w(t491, Z2);
									x22 = bsl_w(t477, t492, x22);
								}
							}
							let t493 = t443 & live;
							let t494 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t495 = t402 & live;
					let t496 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t497 = live;
				loop {
					let t498 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t497 = t497 & t498;
					if !any(&t497) { break; }
					let mut t499 = Z2;
					let t500: R<2>;
					let t501 = bits(&t497);
					if t501.count_ones() <= 2 {
						let mut t502 = [0u32; 8];
						let mut t503 = t501;
						while t503 != 0 {
							let j = t503.trailing_zeros() as usize;
							t503 &= t503 - 1;
							let t504 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t502[j] = vgetq_lane_u32::<0>(t504[0]);
						}
						t500 = regs2(t502);
					} else {
						t500 = i343a98448a0b0659(l, lid0, t497, x11, x14, x15, x65, x17, x18);
					}
					let t505 = splat(4294967295u32);
					let t506 = ceq_r(t500, t505);
					let t507 = t497 & !t506;
					let mut t508: R<2> = t506;
					if any(&t507) {
						let t509: R<2>;
						let t510 = bits(&t507);
						if t510.count_ones() <= 2 {
							let mut t511 = [0u32; 8];
							let mut t512 = t510;
							while t512 != 0 {
								let j = t512.trailing_zeros() as usize;
								t512 &= t512 - 1;
								let t513 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t511[j] = vgetq_lane_u32::<0>(t513[0]);
							}
							t509 = regs2(t511);
						} else {
							t509 = i55481fb557eee282(l, lid0, t507, x11, x14, x15, x65, x17);
						}
						let t514 = !t509;
						t508 = bsl_r(t507, t514, t508);
					}
					let t515 = t497 & t508;
					if any(&t515) {
						t499 = t499 | t515;
					}
					let t516: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t497[r], live[r]), t499[r])));
					if any(&t516) {
						let t517 = splat(1610612736u32);
						let t518 = t517 | x24;
						let t519: R<2>;
						let t520 = bits(&t516);
						if t520.count_ones() <= 2 {
							let mut t521 = [0u32; 8];
							let mut t522 = t520;
							while t522 != 0 {
								let j = t522.trailing_zeros() as usize;
								t522 &= t522 - 1;
								let t523 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t521[j] = t523;
							}
							t519 = regs2(t521);
						} else {
							let t524 = i42df9b8a8d868343(l, lid0, t516, x15, x65, 3u32);
							t519 = splat(t524);
						}
						let t525 = words2(t519);
						stj_u32(t516, t518, |j| (x15 as *mut u8).add(t525[j] as usize * 1));
						let t526 = x24;
						x24 = x24 - t516;
					}
					let t527 = t497 & live;
					let t528 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t529 = bits(&live);
				if t529 != 0 {
				    let j = 31 - t529.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x24)[j]);
				}
				x66 = 0u32;
				let mut t530 = live;
				loop {
					let t531 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t530 = t530 & t531;
					if !any(&t530) { break; }
					let mut t532 = Z2;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t533: R<2>;
						let t534 = bits(&t530);
						if t534.count_ones() <= 2 {
							let mut t535 = [0u32; 8];
							let mut t536 = t534;
							while t536 != 0 {
								let j = t536.trailing_zeros() as usize;
								t536 &= t536 - 1;
								let t537 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t535[j] = vgetq_lane_u32::<0>(t537[0]);
							}
							t533 = regs2(t535);
						} else {
							t533 = i343a98448a0b0659(l, lid0, t530, x11, x14, x15, x68, x17, x18);
						}
						let t538 = splat(x66);
						let t539 = ceq_r(t533, t538);
						let t540 = t530 & t539;
						let mut t541: R<2> = t539;
						if any(&t540) {
							let t542: R<2>;
							let t543 = bits(&t540);
							if t543.count_ones() <= 2 {
								let mut t544 = [0u32; 8];
								let mut t545 = t543;
								while t545 != 0 {
									let j = t545.trailing_zeros() as usize;
									t545 &= t545 - 1;
									let t546 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t544[j] = vgetq_lane_u32::<0>(t546[0]);
								}
								t542 = regs2(t544);
							} else {
								t542 = i55481fb557eee282(l, lid0, t540, x11, x14, x15, x68, x17);
							}
							let t547 = !t542;
							t541 = bsl_r(t540, t547, t541);
						}
						let t548 = t530 & t541;
						{
							let t549 = x67;
							x67 = x67 - t548;
						}
						let t550 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t551 = ceq_r(x67, t11);
					let t552 = t530 & t551;
					if any(&t552) {
						t532 = t532 | t552;
					}
					let t553: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t530[r], live[r]), t532[r])));
					if any(&t553) {
						let t554: R<4>;
						let t555 = bits(&t553);
						if t555.count_ones() <= 2 {
							let mut t556 = [0u32; 16];
							let mut t557 = t555;
							while t557 != 0 {
								let j = t557.trailing_zeros() as usize;
								t557 &= t557 - 1;
								let t558: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t559 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t558);
								let t560: u64 = t559 as usize as u64;
								t556[j] = t560 as u32;
								t556[8 + j] = (t560 >> 32) as u32;
							}
							t554 = regs4(t556);
						} else {
							let t561: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t562 = if760e5411abc21d8(l, lid0, t553, arg0, t561);
							t554 = splat64(t562 as usize as u64);
						}
						x69 = ifdd8b38b53c3bef1(l, lid0, t553, t554, x67);
						let t563 = splat(4294967295u32);
						let t564 = ceq_r(x69, t563);
						let mut t565 = Z2;
						let t566 = t553 & t564;
						let t567 = t553 & !t564;
						{
							let t568 = splat(268435455u32);
							t565 = bsl_r(t566, t568, t565);
						}
						{
							t565 = bsl_r(t567, x69, t565);
						}
						x70 = t565;
						x71 = 0u32;
						let mut t569 = t553;
						loop {
							let t570 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t569 = t569 & t570;
							if !any(&t569) { break; }
							let mut t571 = Z2;
							let t572: R<2>;
							let t573 = bits(&t569);
							if t573.count_ones() <= 2 {
								let mut t574 = [0u32; 8];
								let mut t575 = t573;
								while t575 != 0 {
									let j = t575.trailing_zeros() as usize;
									t575 &= t575 - 1;
									let t576 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t574[j] = vgetq_lane_u32::<0>(t576[0]);
								}
								t572 = regs2(t574);
							} else {
								t572 = i343a98448a0b0659(l, lid0, t569, x11, x14, x15, x71, x17, x18);
							}
							let t577 = splat(x66);
							let t578 = cne_r(t572, t577);
							let t579 = t569 & !t578;
							let mut t580: R<2> = t578;
							if any(&t579) {
								let t581: R<2>;
								let t582 = bits(&t579);
								if t582.count_ones() <= 2 {
									let mut t583 = [0u32; 8];
									let mut t584 = t582;
									while t584 != 0 {
										let j = t584.trailing_zeros() as usize;
										t584 &= t584 - 1;
										let t585 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t583[j] = vgetq_lane_u32::<0>(t585[0]);
									}
									t581 = regs2(t583);
								} else {
									t581 = i55481fb557eee282(l, lid0, t579, x11, x14, x15, x71, x17);
								}
								t580 = bsl_r(t579, t581, t580);
							}
							let t586 = t569 & t580;
							if any(&t586) {
								t571 = t571 | t586;
							}
							let t587: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t569[r], live[r]), t571[r])));
							if any(&t587) {
								let t588 = splat(1610612736u32);
								let t589 = t588 | x70;
								let t590: R<2>;
								let t591 = bits(&t587);
								if t591.count_ones() <= 2 {
									let mut t592 = [0u32; 8];
									let mut t593 = t591;
									while t593 != 0 {
										let j = t593.trailing_zeros() as usize;
										t593 &= t593 - 1;
										let t594 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t592[j] = t594;
									}
									t590 = regs2(t592);
								} else {
									let t595 = i42df9b8a8d868343(l, lid0, t587, x15, x71, 3u32);
									t590 = splat(t595);
								}
								let t596 = words2(t590);
								stj_u32(t587, t589, |j| (x15 as *mut u8).add(t596[j] as usize * 1));
								let t597 = splat(268435455u32);
								let t598 = cne_r(x70, t597);
								let t599 = t587 & t598;
								{
									let t600 = x70;
									x70 = x70 - t599;
									let t601 = x22 + splat64(1u64);
									let t602 = x22;
									x22 = bsl_w(t599, t601, x22);
								}
							}
							let t603 = t569 & live;
							let t604 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t605 = t530 & live;
					let t606 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t607 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t608 = words4(t607);
				let t609 = bits(&live);
				if t609 != 0 { let j = 31 - t609.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t608[8 + j] as u64) << 32 | t608[j] as u64); }
			}
		}
	}
}

/// `wave_filter_count_inner`.
pub(super) unsafe fn i9001f55ca6d7af9b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x13 = ib23290c7d4749a89(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 5u32);
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3155d5f1660c1e67(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i587e86277fb7cf72(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 5u32);
			let t22 = splat(1342177280u32);
			let t23 = t22 | x15;
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i3440cf059c1b5924(l, lid0, live, t24, t0, t25);
			let t27 = words2(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `bloom_word_at`.
pub(super) unsafe fn i90030c83b6b4079c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0x = [0u32; 8];
	let mut t0y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t0y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t0x[j] = (t0x[j] as u32).checked_div(t0y[j] as u32).unwrap_or(0) as u32; }
	let t1: R<2> = R([vld1q_u32(t0x.as_ptr().add(0)), vld1q_u32(t0x.as_ptr().add(4))]);
	let t2 = i5845be1e213cca04(l, lid0, live, x1, t1);
	let t3 = splat(8u32);
	let t4 = t3 * t2;
	let t5 = splat(400u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	x4 = lo(t8);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i1c43e472eaa43ec5(l, lid0, live, t9, x4, 8u32);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_rem(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<2> = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let t13 = t3 * t12;
	res = t10 + t13;
	return res;
}

/// `order_passes_again_inner`.
pub(super) unsafe fn i90568f5ea64dd352(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t23 = i4756511ec015e010(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t41 = ie3a42947ca1a5272(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie3a42947ca1a5272(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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

/// `merge_open_items_inner`.
pub(super) unsafe fn i906e547c494d9d9a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4c4ae921d2e5a9dc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4c4ae921d2e5a9dc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

