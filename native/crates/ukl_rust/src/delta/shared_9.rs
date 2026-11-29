//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_part_rows`.
pub(super) unsafe fn i6e4a4cd497ad848f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> [[u8; 8]; 8] {
	let [mut x3, mut x2_0, mut x2_4] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t2, 4160);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t3, 4160);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t4, 4160);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = t7 & live;
	if any(&t8) {
		let mut t9 = [[0u8; 8]; 8];
		let t10 = words2(x2_0);
		let t11 = words2(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		for j in 0..8 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = i8b5912acd95e94a1(l, lid0, live, x0b, x0i, x1);
	let t12 = ceq_r(x3, t6);
	let t13 = live & t12;
	if any(&t13) {
		x2_4 = bsl_r(t13, x2_0, x2_4);
		let mut t14 = [[0u8; 8]; 8];
		let t15 = words2(x2_0);
		let t16 = words2(x2_4);
		for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t15[j]); (t14[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words2(t13);
		for j in 0..8 { if t17[j] != 0 { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !t13;
	}
	if any(&live) {
		let t18 = ix_on(live, t1);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t18, 4160);
		let t20 = ix_on(live, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22: R<4>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = words4(t21);
			let t25 = words2(x3);
			let mut t26 = [0u32; 16];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat64((((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8) as usize as u64);
				let t29 = splat(t25[j]);
				let t30 = splat(4u32);
				let t31 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t28, t29, t30);
				t26[j] = vgetq_lane_u32::<0>(t31[0]);
				t26[8 + j] = vgetq_lane_u32::<0>(t31[2]);
			}
			t22 = regs4(t26);
		} else {
			let t32 = splat(4u32);
			t22 = ifae7371b4c1011fc(l, lid0, live, t21, x3, t32);
		}
		let t33: R<2> = lo(t22);
		x2_0 = t19 + t33;
		let t34 = ix_on(live, t1);
		let t35 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t34, 4160);
		let t36: R<4>;
		let t37 = bits(&live);
		if t37.count_ones() <= 2 {
			let t38 = words4(t35);
			let t39 = words2(x3);
			let mut t40 = [0u32; 16];
			let mut t41 = t37;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42 = splat64((((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8) as usize as u64);
				let t43 = splat(t39[j]);
				let t44 = splat(2u32);
				let t45 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t42, t43, t44);
				t40[j] = vgetq_lane_u32::<0>(t45[0]);
				t40[8 + j] = vgetq_lane_u32::<0>(t45[2]);
			}
			t36 = regs4(t40);
		} else {
			let t46 = splat(2u32);
			t36 = ifae7371b4c1011fc(l, lid0, live, t35, x3, t46);
		}
		let t47: R<2> = lo(t36);
		x2_4 = x2_0 + t47;
		let mut t48 = [[0u8; 8]; 8];
		let t49 = words2(x2_0);
		let t50 = words2(x2_4);
		for j in 0..8 { (t48[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t49[j]); (t48[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t50[j]); }
		let t51 = words2(live);
		for j in 0..8 { if t51[j] != 0 { res[j] = (((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `sk_clear`.
pub(super) unsafe fn i6eb3ab090d767fc8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	sta_u64(x0, live, t0);
	let t1 = x0 + splat64(8u64);
	sta_u64(t1, live, t0);
	let t2 = x0 + splat64(16u64);
	sta_u64(t2, live, t0);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t3 = x0 + splat64(80u64);
		let t4 = t3 + splat64(x1 as u64);
		let t5 = splat(0u8 as u32);
		sta_u8(t4, live, t5);
		let t6 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		let t7 = x0 + splat64(336u64);
		let t8 = t7 + splat64((x2 as u64).wrapping_mul(4u64));
		let t9 = splat(0i32 as u32);
		sta_u32(t8, live, t9);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `phase_parts`.
pub(super) unsafe fn i6ef9374565386c70(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<4>, x4: R<2>) {
	let mut x6 = [[0u8; 48]; 8];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i4e95350f6e635b18(l, lid0, live, x1b, x1i, x4);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x5_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = ix_on(live, t1);
	x5_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 24);
	let t4 = ix_on(live, t1);
	x5_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x5_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ix_on(live, t1);
	x5_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 24);
	let t7 = ix_on(live, t1);
	x5_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 24);
	let t8 = words2(live);
	for j in 0..8 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = ic62212d0eea14a16(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words2(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = ic282875e4227366c(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = ic282875e4227366c(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t13 = t11 - t12;
	let t14 = words2(t1);
	stj_u64(live, t13, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
	let t15 = cat_w(lo(x5_12), Z2);
	let t16 = words2(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
	let t17 = cat_w(lo(x5_16), Z2);
	let t18 = words2(t1);
	stj_u64(live, t17, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
	let t19 = cat_w(lo(x5_8), Z2);
	let t20 = words2(t1);
	stj_u64(live, t19, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 48));
	let t21 = cat_w(lo(x5_20), Z2);
	let t22 = words2(t1);
	stj_u64(live, t21, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t22[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t23 = ib5943c7806a6750c(l, lid0, live, x3);
		let t24 = ix_on(live, t1);
		let t25 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t24, 48);
		i567485f0766ed501(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `order_fences_items_inner`.
pub(super) unsafe fn i6f3c5b7834ecfc6c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i0a3588a4a5728778(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `ord_a1`.
pub(super) unsafe fn i6f3daec9ceb0a251(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i8704a1b264fb0c73(l, lid0, live, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32))));
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `delta_set_grid`.
pub(super) unsafe fn i6f5cf80dd2ffc61f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(7);
		let t3 = words2(x2);
		t1 = { let j = t2; t3[j] };
	} else {
		let t4 = splat(8u32);
		let t5 = x2 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8: R<2> = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-3))));
		let t9 = (bits(&live).trailing_zeros() as usize).min(7);
		let t10 = words2(t8);
		t1 = { let j = t9; t10[j] };
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `ukl_sg_inclusive_sum`.
#[inline]
pub(super) unsafe fn i6febb20068fdc779(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i55f9ebaafbad9858(l, lid0, live, x0, x1);
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i7073a4a70e5df7c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = idb1e545a137c34cd(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u64, x0);
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i708067e62afcc7c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x3, mut x4, mut x5] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<4>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i3ef2e6037b3adfc2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i68321b031149ebd5(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i68321b031149ebd5(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = icf351f81c0f3d05d(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z2;
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = t18 & t20;
		t15 = t15 & t21;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = t22 & t24;
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = x3 + x4;
			let t30 = t28 + t29;
			let t31 = lda_u8(t30, t22);
			let t32: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t33 = splat(255u32);
			let t34 = t32 & t33;
			let t35 = cne_r(t31, t34);
			let t36 = t25 | t35;
			let t37 = t22 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t22 & live;
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = x4 + splat64(1u64);
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = t22 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t43 = Z2;
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = t44 & t45;
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn i70be7940f727e75f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn i7156d73922a7b8ca(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic854225e04112459(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i71591a01e8273231(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = ifae7371b4c1011fc(l, lid0, live, t4, x1, x2);
	return res;
}

/// `k0_term`.
pub(super) unsafe fn i71749e031f5422a0(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x6 = [[0u8; 24]; 8];
	let mut x7 = [[0u8; 24]; 8];
	let mut x8 = [[0u8; 24]; 8];
	let mut x9 = [[0u8; 16]; 8];
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = ia49a949f22bb0a3f(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		loop {
			let t3 = words2(t2);
			for j in 0..8 { if t3[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t4 = iota(0u32);
			let t5 = words2(t4);
			stj_u64(t2, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 24));
			let t6 = cat_w(lo(x2), Z2);
			let t7 = words2(t4);
			stj_u64(t2, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 24));
			let t8 = i232802f0db455027(l, lid0, t2, &mut (*x0), x2);
			let t9 = words2(t4);
			stj_u64(t2, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t9[j] as usize * 24));
			let t10 = bits(&t2);
			if t10.count_ones() <= 2 {
				let mut t11 = t10;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12: *const u8 = ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t13 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
					let t14 = splat64(t12 as usize as u64);
					i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t13, 3u32, t14);
				}
			} else {
				let t15 = iota(x1i);
				let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t15[r], vdupq_n_u32(136))));
				let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t15[r], vdupq_n_u32(136))));
				let t18 = cat_w(lo(t16), lo(t17));
				let t19 = splat64(x1b as usize as u64) + t18;
				let t20 = cat_w(lo(t19), hi(t19));
				let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(24))));
				let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(24))));
				let t23 = cat_w(lo(t21), lo(t22));
				let t24 = splat64((x6.as_mut_ptr() as *const u8) as usize as u64) + t23;
				let t25 = cat_w(lo(t24), hi(t24));
				i6876e7e4e970b30c(l, lid0, t2, t20, 3u32, t25);
			}
			if !(0i32 != 0) { break; }
		}
	}
	let t26 = live & !t1;
	if any(&t26) {
		let t27 = splat(46u32);
		let t28 = ceq_r(x4, t27);
		let t29 = t26 & t28;
		if any(&t29) {
			let t30 = i880265c9929fb93b(l, lid0, t29, &mut (*x0), x2);
			let t31 = Z2;
			let t32 = ceq_r(t30, t31);
			let t33 = t29 & t32;
			if any(&t33) {
				let mut t34 = t33;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t34, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t34, t31, res);
					live = live & !t34;
					t34 = t34 & live;
					if any(&t34) {
						let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t34 = t34 & t35;
					}
					if !any(&t34) { break; }
				}
			}
			let t36 = t29 & live;
			if any(&t36) {
				loop {
					let t37 = words2(t36);
					for j in 0..8 { if t37[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t38 = iota(0u32);
					let t39 = words2(t38);
					stj_u64(t36, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t39[j] as usize * 24));
					let t40 = cat_w(lo(x2), Z2);
					let t41 = words2(t38);
					stj_u64(t36, t40, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t41[j] as usize * 24));
					let t42 = i880265c9929fb93b(l, lid0, t36, &mut (*x0), x2);
					let t43 = cat_w(lo(t42), Z2);
					let t44 = words2(t38);
					stj_u64(t36, t43, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t44[j] as usize * 24));
					let t45 = bits(&t36);
					if t45.count_ones() <= 2 {
						let mut t46 = t45;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47: *const u8 = ((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t48 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
							let t49 = splat64(t47 as usize as u64);
							i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t48, 4u32, t49);
						}
					} else {
						let t50 = iota(x1i);
						let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t50[r], vdupq_n_u32(136))));
						let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t50[r], vdupq_n_u32(136))));
						let t53 = cat_w(lo(t51), lo(t52));
						let t54 = splat64(x1b as usize as u64) + t53;
						let t55 = cat_w(lo(t54), hi(t54));
						let t56: R<2> = R(core::array::from_fn(|r| vmulq_u32(t38[r], vdupq_n_u32(24))));
						let t57: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t38[r], vdupq_n_u32(24))));
						let t58 = cat_w(lo(t56), lo(t57));
						let t59 = splat64((x7.as_mut_ptr() as *const u8) as usize as u64) + t58;
						let t60 = cat_w(lo(t59), hi(t59));
						i6876e7e4e970b30c(l, lid0, t36, t55, 4u32, t60);
					}
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t61 = t26 & !t28;
		if any(&t61) {
			let t62 = splat(44u32);
			let t63 = ceq_r(x4, t62);
			let t64 = t61 & t63;
			if any(&t64) {
				let t65 = i8d022b7aa806ef61(l, lid0, t64, &mut (*x0), x2, &mut x5);
				let t66 = !t65;
				let t67 = t64 & t66;
				if any(&t67) {
					let mut t68 = t67;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t68, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t69 = splat(1u32);
						res = bsl_r(t68, t69, res);
						live = live & !t68;
						t68 = t68 & live;
						if any(&t68) {
							let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t68 = t68 & t70;
						}
						if !any(&t68) { break; }
					}
				}
				let t71 = t64 & live;
				if any(&t71) {
					loop {
						let t72 = words2(t71);
						for j in 0..8 { if t72[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t73 = iota(0u32);
						let t74 = words2(t73);
						stj_u64(t71, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t74[j] as usize * 24));
						let t75 = cat_w(lo(x2), Z2);
						let t76 = words2(t73);
						stj_u64(t71, t75, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t76[j] as usize * 24));
						let t77 = words2(t73);
						stj_u64(t71, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t77[j] as usize * 24));
						let t78 = bits(&t71);
						if t78.count_ones() <= 2 {
							let mut t79 = t78;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t81 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
								let t82 = splat64(t80 as usize as u64);
								i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t81, 5u32, t82);
							}
						} else {
							let t83 = iota(x1i);
							let t84: R<2> = R(core::array::from_fn(|r| vmulq_u32(t83[r], vdupq_n_u32(136))));
							let t85: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t83[r], vdupq_n_u32(136))));
							let t86 = cat_w(lo(t84), lo(t85));
							let t87 = splat64(x1b as usize as u64) + t86;
							let t88 = cat_w(lo(t87), hi(t87));
							let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t73[r], vdupq_n_u32(24))));
							let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t73[r], vdupq_n_u32(24))));
							let t91 = cat_w(lo(t89), lo(t90));
							let t92 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t91;
							let t93 = cat_w(lo(t92), hi(t92));
							i6876e7e4e970b30c(l, lid0, t71, t88, 5u32, t93);
						}
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t94 = t61 & !t63;
			if any(&t94) {
				let t95 = splat(43u32);
				let t96 = ceq_r(x4, t95);
				let t97 = t94 & t96;
				if any(&t97) {
					loop {
						let t98 = words2(t97);
						for j in 0..8 { if t98[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t99 = iota(0u32);
						let t100 = words2(t99);
						stj_u64(t97, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t100[j] as usize * 16));
						let t101 = cat_w(lo(x2), Z2);
						let t102 = words2(t99);
						stj_u64(t97, t101, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t102[j] as usize * 16));
						let t103 = bits(&t97);
						if t103.count_ones() <= 2 {
							let mut t104 = t103;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105: *const u8 = ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
								let t106 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
								let t107 = splat64(t105 as usize as u64);
								i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t106, 6u32, t107);
							}
						} else {
							let t108 = iota(x1i);
							let t109: R<2> = R(core::array::from_fn(|r| vmulq_u32(t108[r], vdupq_n_u32(136))));
							let t110: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t108[r], vdupq_n_u32(136))));
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x1b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							let t114: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t99[r])));
							let t115: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t99[r])));
							let t116 = cat_w(t114, t115);
							let t117 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							i6876e7e4e970b30c(l, lid0, t97, t113, 6u32, t118);
						}
						if !(0i32 != 0) { break; }
					}
				}
				let t119 = t94 & !t96;
				if any(&t119) {
					let mut t120 = t119;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t120, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t121 = splat(2u32);
						res = bsl_r(t120, t121, res);
						live = live & !t120;
						t120 = t120 & live;
						if any(&t120) {
							let t122 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t120 = t120 & t122;
						}
						if !any(&t120) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t123 = splat(4294967295u32);
		res = bsl_r(live, t123, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn i720af3b7b192da93(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie4fb86333cd7a6d1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i729d339bfce10a41(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7b7d65021b8a52f8(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i72d0159f770232ab(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
		x3 = lda_u64(t3, t0);
		x4 = x2;
		loop {
			let mut t4 = splat(if x4 > 0u32 { u32::MAX } else { 0 });
			if (((x4) > (0u32))) {
				let t5 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64);
				let t6 = lda_u64(t5, t0);
				t4 = lt64s(x3, t6);
			}
			let t7 = t4 & t0;
			if !any(&t7) { break; }
			let t8 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64);
			let t9 = lda_u64(t8, t0);
			let t10 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
			sta_u64(t10, t0, t9);
			let t11 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t12 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		sta_u64(t12, t0, x3);
		let t13 = t0 & live;
		let t14 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t15 = Z2;
	x5 = t15;
	x6 = 0u32;
	let mut t16 = live;
	loop {
		let t17 = splat(x6);
		let t18 = clt_r(t17, x1);
		t16 = t16 & t18;
		if !any(&t16) { break; }
		let t19 = ceq_r(x5, t15);
		let t20 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
		let t21 = lda_u64(t20, t16);
		let t22 = splat(1u32);
		let t23 = x5 - t22;
		let t24 = splat(8u32);
		let t25 = t24 * t23;
		let t26 = splat(336u32);
		let t27 = t26 + t25;
		let t28: R<2> = lo(t27);
		let t29 = x0 + cat_w(t28, Z2);
		let t30 = lda_u64(t29, t16);
		let t31 = ne64(t21, t30);
		let t32 = t19 | t31;
		let t33 = t32 & t16;
		if any(&t33) {
			let t34 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
			let t35 = lda_u64(t34, t16);
			let t36 = x5;
			x5 = x5 - t16;
			let t37 = t24 * t36;
			let t38 = t26 + t37;
			let t39: R<2> = lo(t38);
			let t40 = x0 + cat_w(t39, Z2);
			sta_u64(t40, t16, t35);
		}
		let t41 = t16 & live;
		let t42 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t43 = splat(8u32);
	let t44 = t43 * x5;
	let t45 = splat(16u32);
	let t46 = t45 + t44;
	let t47 = x0 + splat64(320u64);
	let t48 = cat_w(lo(t46), Z2);
	sta_u64(t47, live, t48);
	let t49 = x0 + splat64(328u64);
	let t50 = cat_w(lo(x5), Z2);
	sta_u64(t49, live, t50);
	res = x5;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn i730610c82ac927a9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i2616548eddfc42a5(l, lid0, live, x0, x1, x2);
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

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `kept_of`.
pub(super) unsafe fn i736a69975cc728f3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: R<4>, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i29449ef87ecca910(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z2;
	let t1 = iota(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i936ffd945dca802c(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = t7 & t9;
		if !any(&t7) { break; }
		let mut t10 = Z2;
		let t11 = i9d1e4ce3520e6850(l, lid0, t7, arg0, x1, x13);
		let t12 = !t11;
		let t13 = t7 & t12;
		if any(&t13) {
			t10 = t10 | t13;
		}
		let t14: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = x7 + x12;
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i244df549aa371225(l, lid0, t14, t16, t17, x13, t18);
					let t20 = bits(&t14);
					if t20.count_ones() <= 2 {
						let t21 = words2(t15);
						let t22 = words4(t19);
						let mut t23 = t20;
						while t23 != 0 {
							let j = t23.trailing_zeros() as usize;
							t23 &= t23 - 1;
							let t24 = splat64(x6 as usize as u64);
							let t25 = splat(t21[j]);
							let t26 = splat64((((t22[8 + j] as u64) << 32 | t22[j] as u64) as i64) as u64);
							i38db9bbbc7b2a317(l, lid0, splat(u32::MAX), t24, t25, x14, t26);
						}
					} else {
						let t27 = splat64(x6 as usize as u64);
						i38db9bbbc7b2a317(l, lid0, t14, t27, t15, x14, t19);
					}
					let t28 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t29 = x7 + x12;
				let t30 = bits(&t14);
				if t30.count_ones() <= 2 {
					let t31 = words2(t29);
					let t32 = words2(x5);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = splat64(x6 as usize as u64);
						let t35 = splat(t31[j]);
						let t36 = splat((t32[j] as i32) as u32);
						ieb155301f9059575(l, lid0, splat(u32::MAX), t34, t35, t36);
					}
				} else {
					let t37 = splat64(x6 as usize as u64);
					ieb155301f9059575(l, lid0, t14, t37, t29, x5);
				}
			}
			let t38 = ne64(x8, splat64(0u64));
			let t39 = splat(x10);
			let t40 = ceq_r(x5, t39);
			let t41 = t38 & t40;
			let t42 = t41 & t14;
			if any(&t42) {
				let t43 = x9 + x12;
				let t44 = bits(&t14);
				if t44.count_ones() <= 2 {
					let t45 = words4(x8);
					let t46 = words2(t43);
					let t47 = words4(x4);
					let mut t48 = t44;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = splat64((((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8) as usize as u64);
						let t50 = splat(t46[j]);
						let t51 = splat64((((t47[8 + j] as u64) << 32 | t47[j] as u64) as i64) as u64);
						i616b75bd3178b45a(l, lid0, splat(u32::MAX), t49, t50, t51);
					}
				} else {
					i616b75bd3178b45a(l, lid0, t14, x8, t43, x4);
				}
			}
			let t52 = x12;
			x12 = x12 - t14;
		}
		let t53 = t7 & live;
		let t54: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
		let t55: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
		let t56 = cat_w(lo(t54), lo(t55));
		let t57 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t56;
		let t58 = cat_w(lo(t57), hi(t57));
		let t59 = i936ffd945dca802c(l, lid0, t53, t58);
		x13 = bsl_r(t53, t59, x13);
	}
	res = x12;
	return res;
}

/// `k0_item`.
pub(super) unsafe fn i742a904f1cf694d5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4: &mut [R<4>; 25], x5: &mut R<2>) -> R<2> {
	let mut x9 = Z2;
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i70be7940f727e75f(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i42e747b7a081e899(l, lid0, live, x7);
	let t7 = ia4bb37e588b9217d(l, lid0, live, x9);
	let t8 = i3f99d7c884144aec(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = t9 * t8;
	let t11 = t7 + t10;
	let t12 = splat(2u32);
	let t13 = t12 * x3;
	let t14 = Z2;
	let t15 = t13 + t14;
	let t16 = splat(4u32);
	let t17 = t16 * t15;
	let t18 = t11 + t17;
	let t19: R<2> = lo(t18);
	let t20 = x6 + cat_w(t19, Z2);
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t22 = i276c53702ee3d741(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t23 = iota(0u32);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t24, 168);
	(*x4)[0] = bsl_w(live, t25, (*x4)[0]);
	let t26 = ix_on(live, t23);
	let t27 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t26, 168);
	(*x4)[1] = bsl_w(live, t27, (*x4)[1]);
	let t28 = ix_on(live, t23);
	let t29 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 168);
	(*x4)[2] = bsl_w(live, t29, (*x4)[2]);
	let t30 = ix_on(live, t23);
	let t31 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 168);
	(*x4)[3] = bsl_w(live, t31, (*x4)[3]);
	let t32 = ix_on(live, t23);
	let t33 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(32) as *const u8, t32, 168);
	(*x4)[4] = bsl_w(live, t33, (*x4)[4]);
	let t34 = ix_on(live, t23);
	let t35 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(40) as *const u8, t34, 168);
	(*x4)[5] = bsl_w(live, t35, (*x4)[5]);
	let t36 = ix_on(live, t23);
	let t37 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(48) as *const u8, t36, 168);
	(*x4)[6] = bsl_w(live, t37, (*x4)[6]);
	let t38 = ix_on(live, t23);
	let t39 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(56) as *const u8, t38, 168);
	(*x4)[7] = bsl_w(live, t39, (*x4)[7]);
	let t40 = ix_on(live, t23);
	let t41 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(64) as *const u8, t40, 168);
	(*x4)[8] = bsl_w(live, t41, (*x4)[8]);
	let t42 = ix_on(live, t23);
	let t43 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(72) as *const u8, t42, 168);
	(*x4)[9] = bsl_w(live, t43, (*x4)[9]);
	let t44 = ix_on(live, t23);
	let t45 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(80) as *const u8, t44, 168);
	(*x4)[10] = bsl_w(live, t45, (*x4)[10]);
	let t46 = ix_on(live, t23);
	let t47 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(88) as *const u8, t46, 168);
	(*x4)[11] = bsl_w(live, t47, (*x4)[11]);
	let t48 = ix_on(live, t23);
	let t49 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(96) as *const u8, t48, 168);
	(*x4)[12] = bsl_w(live, t49, (*x4)[12]);
	let t50 = ix_on(live, t23);
	let t51 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(104) as *const u8, t50, 168);
	(*x4)[13] = bsl_w(live, t51, (*x4)[13]);
	let t52 = ix_on(live, t23);
	let t53 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(112) as *const u8, t52, 168);
	(*x4)[14] = bsl_w(live, t53, (*x4)[14]);
	let t54 = ix_on(live, t23);
	let t55 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(120) as *const u8, t54, 168);
	(*x4)[15] = bsl_w(live, t55, (*x4)[15]);
	let t56 = ix_on(live, t23);
	let t57 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(128) as *const u8, t56, 168);
	(*x4)[16] = bsl_w(live, t57, (*x4)[16]);
	let t58 = ix_on(live, t23);
	let t59 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(136) as *const u8, t58, 168);
	(*x4)[17] = bsl_w(live, t59, (*x4)[17]);
	let t60 = ix_on(live, t23);
	let t61 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(144) as *const u8, t60, 168);
	(*x4)[18] = bsl_w(live, t61, (*x4)[18]);
	let t62 = ix_on(live, t23);
	let t63 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(152) as *const u8, t62, 168);
	(*x4)[19] = bsl_w(live, t63, (*x4)[19]);
	let t64 = ix_on(live, t23);
	let t65 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(160) as *const u8, t64, 168);
	(*x4)[20] = bsl_w(live, t65, (*x4)[20]);
	let t66 = ic5c2c3e00dec9560(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	(*x4)[21] = bsl_w(live, t66, (*x4)[21]);
	let t67 = x6 + splat64(384u64);
	let t68: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t69 = ldj_u32(|j| (t68[j] as *const u8) as *const u8);
	let t70 = cat_w(lo(t69), Z2);
	(*x4)[22] = bsl_w(live, t70, (*x4)[22]);
	let t71 = x6 + splat64(388u64);
	let t72: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
	let t74 = cat_w(lo(t73), Z2);
	(*x4)[23] = bsl_w(live, t74, (*x4)[23]);
	let t75 = x6 + splat64(392u64);
	let t76: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = cat_w(lo(t77), Z2);
	(*x4)[24] = bsl_w(live, t78, (*x4)[24]);
	let t79 = ia4bb37e588b9217d(l, lid0, live, x9);
	let t80 = i3f99d7c884144aec(l, lid0, live, x6, x9);
	let t81 = t9 * t80;
	let t82 = t79 + t81;
	let t83 = t12 * x3;
	let t84 = splat(1u32);
	let t85 = t83 + t84;
	let t86 = t16 * t85;
	let t87 = t82 + t86;
	let t88: R<2> = lo(t87);
	let t89 = x6 + cat_w(t88, Z2);
	res = lda_u32(t89, live);
	return res;
}

/// `order_passes_items_inner`.
pub(super) unsafe fn i74481a60c6c0c735(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8142e770eb11038e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `phase_ixopen`.
pub(super) unsafe fn i747f2d1e37c05c8d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let mut t6 = Z2;
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = words4(x0);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = splat(x3);
				let t14 = i2b170609c6dafd00(l, lid0, splat(u32::MAX), t12, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t13);
				t10[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t7 = regs2(t10);
		} else {
			let t15 = splat(x3);
			t7 = i6055575a4875edd9(l, lid0, t0, x0, x1b, x1i, t15);
		}
		x4 = t7;
		let t16 = ix_on(t0, t1);
		x5 = ld_u32(x1b.wrapping_add(4u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 200);
		let t17 = Z2;
		let t18 = x4 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		sta_u32(t20, t0, x5);
		x6 = 0u32;
		loop {
			let t21 = splat(x6);
			let t22 = clt_r(t21, x5);
			let t23 = t22 & t0;
			if !any(&t23) { break; }
			let t24 = ix_on(t0, t1);
			let t25 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t24, 200);
			let t26: R<2> = R(core::array::from_fn(|r| vandq_u32(t25[r], vdupq_n_u32(65535))));
			let t27: R<2> = lo(x4);
			let t28 = x0 + cat_w(t27, Z2);
			let t29 = t28 + splat64(8u64);
			let t30 = t29 + splat64(2u32.wrapping_mul(x6) as u64);
			sta_u16(t30, t0, t26);
			let t31 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t32 = splat(1u32);
		let t33 = ceq_r(x5, t32);
		let t34 = ix_on(t0, t1);
		let t35 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t34, 200);
		let t36 = splat(32u32);
		let t37 = t35 + t36;
		let t38: R<2> = lo(t37);
		let t39 = x0 + cat_w(t38, Z2);
		let t40 = lda_u32(t39, t0);
		let t41 = ceq_r(t40, t32);
		let t42 = t33 & t41;
		let t43 = ix_on(t0, t1);
		let t44 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t43, 200);
		let t45: R<2> = lo(t44);
		let t46 = x0 + cat_w(t45, Z2);
		let t47 = t46 + splat64(16u64);
		let t48 = lda_u16(t47, t0);
		let t49 = ix_on(t0, t1);
		let t50 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t49, 200);
		let t51 = ceq_r(t48, t50);
		let t52 = t42 & t51;
		let t53 = t52 & t0;
		if any(&t53) {
			let t54 = splat(4u32);
			let t55 = x4 + t54;
			let t56: R<2> = lo(t55);
			let t57 = x0 + cat_w(t56, Z2);
			sta_u32(t57, t0, t32);
			t6 = t6 | t0;
		}
		let t58: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
		if any(&t58) {
			let t59 = ix_on(t0, t1);
			let t60 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t59, 200);
			let t61 = t60 + t32;
			let t62 = splat(4u32);
			let t63 = t62 * t61;
			let t64 = splat(8u32);
			x7 = i9768c76b245be2e4(l, lid0, t0, arg5, 1u32, t63, t64);
			let t65 = ix_on(t0, t1);
			let t66 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t65, 200);
			let t67 = cgt_r(t66, t32);
			let mut t68 = Z2;
			let t69 = t0 & t67;
			let t70 = t0 & !t67;
			if any(&t69) {
				let t71 = ix_on(t69, t1);
				let t72 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t71, 200);
				t68 = bsl_r(t69, t72, t68);
			}
			{
				t68 = bsl_r(t70, t32, t68);
			}
			let t73 = t64 * t68;
			x8 = i9768c76b245be2e4(l, lid0, t0, arg5, 1u32, t73, t64);
			let t74 = splat(4294967295u32);
			let t75 = ceq_r(x7, t74);
			let t76 = ceq_r(x8, t74);
			let t77 = t75 | t76;
			let t78 = t0 & t77;
			{
				live = live & !t78;
			}
			let t79: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
			if any(&t79) {
				let t80 = ix_on(t79, t1);
				let t81 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t80, 200);
				let t82 = t81 - t32;
				let t83 = splat(24u32);
				let t84 = x4 + t83;
				let t85: R<2> = lo(t84);
				let t86 = x0 + cat_w(t85, Z2);
				let t87 = cat_w(lo(t82), Z2);
				sta_u64(t86, t79, t87);
				let t88 = x4 + t36;
				let t89 = ix_on(t79, t1);
				let t90 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t89, 200);
				let t91 = t90 + t32;
				let t92 = bits(&t79);
				if t92.count_ones() <= 2 {
					let t93 = words4(x0);
					let t94 = words2(t88);
					let t95 = words2(x7);
					let t96 = words2(t91);
					let mut t97 = t92;
					while t97 != 0 {
						let j = t97.trailing_zeros() as usize;
						t97 &= t97 - 1;
						let t98 = splat64((((t93[8 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8) as usize as u64);
						let t99 = splat(t94[j]);
						let t100 = splat(t95[j]);
						let t101 = splat(t96[j]);
						i50b1cfffbbf9ec63(l, lid0, splat(u32::MAX), t98, t99, t100, t101, 4u32);
					}
				} else {
					i50b1cfffbbf9ec63(l, lid0, t79, x0, t88, x7, t91, 4u32);
				}
				let t102 = splat(40u32);
				let t103 = x4 + t102;
				let t104 = ix_on(t79, t1);
				let t105 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t104, 200);
				let t106 = bits(&t79);
				if t106.count_ones() <= 2 {
					let t107 = words4(x0);
					let t108 = words2(t103);
					let t109 = words2(x8);
					let t110 = words2(t105);
					let mut t111 = t106;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = splat64((((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8) as usize as u64);
						let t113 = splat(t108[j]);
						let t114 = splat(t109[j]);
						let t115 = splat(t110[j]);
						i50b1cfffbbf9ec63(l, lid0, splat(u32::MAX), t112, t113, t114, t115, 4u32);
					}
				} else {
					i50b1cfffbbf9ec63(l, lid0, t79, x0, t103, x8, t105, 4u32);
				}
				let t116 = splat(48u32);
				let t117 = x4 + t116;
				let t118 = ix_on(t79, t1);
				let t119 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t118, 200);
				let t120 = t62 * t119;
				let t121 = x8 + t120;
				let t122 = ix_on(t79, t1);
				let t123 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t122, 200);
				let t124 = bits(&t79);
				if t124.count_ones() <= 2 {
					let t125 = words4(x0);
					let t126 = words2(t117);
					let t127 = words2(t121);
					let t128 = words2(t123);
					let mut t129 = t124;
					while t129 != 0 {
						let j = t129.trailing_zeros() as usize;
						t129 &= t129 - 1;
						let t130 = splat64((((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8) as usize as u64);
						let t131 = splat(t126[j]);
						let t132 = splat(t127[j]);
						let t133 = splat(t128[j]);
						i50b1cfffbbf9ec63(l, lid0, splat(u32::MAX), t130, t131, t132, t133, 4u32);
					}
				} else {
					i50b1cfffbbf9ec63(l, lid0, t79, x0, t117, t121, t123, 4u32);
				}
			}
		}
		let t134 = t0 & live;
		let t135 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `phase_segments`.
pub(super) unsafe fn i74b7fc625a63b70f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = i7b686d80dd133358(l, lid0, live, t2, t7, t4, t6);
	let t8 = Z2;
	let t9 = cgt_r(x2, t8);
	let t10 = live & t9;
	let mut t11: R<2> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14 = splat(1u32);
		let t15 = x2 - t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = x3 + t17;
		let t19: R<2> = lo(t18);
		let t20 = t13 + cat_w(t19, Z2);
		let t21 = lda_u32(t20, t10);
		let t22 = ix_on(t10, t0);
		let t23 = ld_u64(x1b as *const u8, t22, 64);
		let t24 = t16 * x2;
		let t25 = x3 + t24;
		let t26: R<2> = lo(t25);
		let t27 = t23 + cat_w(t26, Z2);
		let t28 = lda_u32(t27, t10);
		let t29 = ic838f09841f96fa1(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(0i32 as u32);
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = live & t11;
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = t37 * x2;
		let t39 = t36 + t38;
		let t40: R<2> = lo(t39);
		let t41 = t34 + cat_w(t40, Z2);
		let t42 = splat(0i32 as u32);
		sta_u32(t41, t32, t42);
		live = live & !t32;
	}
	if any(&live) {
		let t43 = splat(0i32 as u32);
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t46, 40);
			let t48 = clt_r(x5, t47);
			let t49 = t44 & t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51 = ceq_r(x5, x2);
				let t52 = t49 & !t51;
				let mut t53: R<2> = t51;
				if any(&t52) {
					let t54 = ix_on(t52, t0);
					let t55 = ld_u64(x1b as *const u8, t54, 64);
					let t56 = splat(4u32);
					let t57 = t56 * x5;
					let t58 = x3 + t57;
					let t59: R<2> = lo(t58);
					let t60 = t55 + cat_w(t59, Z2);
					let t61 = lda_u32(t60, t52);
					let t62 = ix_on(t52, t0);
					let t63 = ld_u64(x1b as *const u8, t62, 64);
					let t64 = t56 * x2;
					let t65 = x3 + t64;
					let t66: R<2> = lo(t65);
					let t67 = t63 + cat_w(t66, Z2);
					let t68 = lda_u32(t67, t52);
					let t69 = ic838f09841f96fa1(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = t44 & t50;
			if !any(&t44) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = t73 * x5;
			let t75 = x3 + t74;
			let t76: R<2> = lo(t75);
			let t77 = t72 + cat_w(t76, Z2);
			let t78 = lda_u32(t77, t44);
			let t79: R<2>;
			let t80 = bits(&t44);
			if t80.count_ones() <= 2 {
				let t81 = words2(t78);
				let mut t82 = [0u32; 8];
				let mut t83 = t80;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = splat(t81[j]);
					let t85 = ic86a3149c5e76e52(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t84);
					t82[j] = vgetq_lane_u32::<0>(t85[0]);
				}
				t79 = regs2(t82);
			} else {
				t79 = i1fa9b290d7497044(l, lid0, t44, x0b, x0i, t78);
			}
			let t86 = x4 + t79;
			x4 = bsl_r(t44, t86, x4);
			let t87 = t44 & live;
			let t88 = splat(1u32);
			let t89 = x5 + t88;
			let t90 = x5;
			x5 = t89;
		}
		let t91 = splat((-1i32) as u32);
		let t92: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r]))));
		let t93 = splat(1i32 as u32);
		let t94: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t93[r]))));
		let t95 = t92 | t94;
		let t96 = live & t95;
		if any(&t96) {
			i146bee5e3689b34e(l, lid0, t96, x1b, x1i, 1u32);
		}
		let t97 = splat((-1i32) as u32);
		let t98: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t97[r]))));
		let mut t99 = Z2;
		let t100 = live & t98;
		let t101 = live & !t98;
		{
			let t102 = splat((-1i32) as u32);
			t99 = bsl_r(t100, t102, t99);
		}
		{
			let t103: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t93[r]))));
			let mut t104 = Z2;
			let t105 = t101 & t103;
			let t106 = t101 & !t103;
			{
				t104 = bsl_r(t105, t93, t104);
			}
			{
				t104 = bsl_r(t106, x4, t104);
			}
			t99 = bsl_r(t101, t104, t99);
		}
		let t107 = ix_on(live, t0);
		let t108 = ld_u64(x1b as *const u8, t107, 64);
		let t109 = ix_on(live, t0);
		let t110 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t109, 64);
		let t111 = splat(4u32);
		let t112 = t111 * x2;
		let t113 = t110 + t112;
		let t114: R<2> = lo(t113);
		let t115 = t108 + cat_w(t114, Z2);
		sta_u32(t115, live, t99);
	}
}

/// `phase_ixplace`.
pub(super) unsafe fn i74c9ca4d95b8b2f3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	x7 = i6055575a4875edd9(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i3693d2357ac36d4b(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = live & t7;
	{
		live = live & !t8;
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = t12 * x4;
		let t14 = x3 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t11 + cat_w(t15, Z2);
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x2b.wrapping_add(192u64 as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 8];
		let mut t21y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
		for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: R<2> = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
		let t23 = t18 + t22;
		let t24 = splat(40u32);
		let t25 = x7 + t24;
		let t26 = i1c43e472eaa43ec5(l, lid0, live, x0, t25, 4u32);
		let t27 = t12 * x6;
		let t28 = t26 + t27;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		sta_u32(t30, live, t23);
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t9);
		let t34 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36 = t35 * x8;
		let t37 = t34 + t36;
		let t38: R<2> = lo(t37);
		let t39 = t32 + cat_w(t38, Z2);
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, 32u64 as u32);
		let t42: R<2> = lo(t41);
		let t43 = splat(!1u32);
		let t44 = t42 & t43;
		let t45 = splat(48u32);
		let t46 = x7 + t45;
		let t47 = i1c43e472eaa43ec5(l, lid0, live, x0, t46, 4u32);
		let t48 = t12 * x6;
		let t49 = t47 + t48;
		let t50: R<2> = lo(t49);
		let t51 = x0 + cat_w(t50, Z2);
		sta_u32(t51, live, t44);
	}
}

/// `state_first`.
pub(super) unsafe fn i759e2a4b582962c6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i29449ef87ecca910(l, lid0, live, arg0, x1, x2, x3);
	let t1 = iota(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w(lo(t5), hi(t5));
	res = i936ffd945dca802c(l, lid0, live, t6);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i75d4f05d4d87f9ab(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i79398be5e746bfb8(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i75e8617cf8be7b7f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	x3 = i1354de21f1216424(l, lid0, live, t1, t2, x2);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	let t5 = x0 + splat64(32u64);
	let t6 = i1354de21f1216424(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn i76874a607abae43f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = x2 - t4;
		let t5: R<4>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words2(x3);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat64((((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = splat64((((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8) as usize as u64);
				let t14 = splat(t9[j]);
				let t15 = i6660580624c1ca44(l, lid0, splat(u32::MAX), t12, t13, t14);
				t10[j] = vgetq_lane_u32::<0>(t15[0]);
				t10[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t5 = regs4(t10);
		} else {
			t5 = i6660580624c1ca44(l, lid0, live, x0, x1, x3);
		}
		x4 = t5;
		let t16 = lo(x4) & t4;
		let t17 = eq64(cat_w(t16, Z2), splat64(0u64));
		let t18 = live & t17;
		{
			let t19 = cat_w(lo(x3), Z2);
			res = bsl_w(t18, t19, res);
			live = live & !t18;
		}
		if any(&live) {
			let t20 = shr64(x4, 2u64 as u32);
			x5 = lo(t20);
			let t21 = x5 - t4;
			let t22 = cge_r(t21, x2);
			let t23 = live & t22;
			{
				let t24 = splat64(4294967295u64);
				res = bsl_w(t23, t24, res);
				live = live & !t23;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t25 = splat(2u32);
				let t26 = lo(x4) & t25;
				let t27 = ne64(cat_w(t26, Z2), splat64(0u64));
				let t28 = live & t27;
				{
					let t29 = cat_w(lo(x6), Z2);
					res = bsl_w(t28, t29, res);
					live = live & !t28;
				}
				if any(&live) {
					let t30 = ceq_r(x6, t0);
					let t31 = live & t30;
					{
						let t32 = splat64(4294967295u64);
						res = bsl_w(t31, t32, res);
						live = live & !t31;
					}
					if any(&live) {
						let t33: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t34 = splat(t33 as u32);
						let t35 = splat((t33 >> 32) as u32);
						let t36 = t34 | x6;
						let t37 = cat_w(t36, lo(t35));
						res = bsl_w(live, t37, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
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

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i78fcc225d21767ea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i79398be5e746bfb8(l, lid0, live, x0, x1, x2);
	let t1 = iac870a8bd94bceb2(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i79398be5e746bfb8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = id5a932b1465afc85(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as usize as u64);
				let t12 = splat64((((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = ibf12e0dfc47d0513(l, lid0, splat(u32::MAX), t11, t12, 1u32);
				t9[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t14 = splat(1u32);
		let t15 = ceq_r(t5, t14);
		let t16 = live & t15;
		if any(&t16) {
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t18: R<2>;
			let t19 = bits(&t16);
			if t19.count_ones() <= 2 {
				let t20 = words4(x0);
				let t21 = words4(x1);
				let t22 = words2(t17);
				let mut t23 = [0u32; 8];
				let mut t24 = t19;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = splat64((((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8) as usize as u64);
					let t26 = splat64((((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8) as usize as u64);
					let t27 = splat(t22[j]);
					let t28 = i8c4b0bf47ab15e17(l, lid0, splat(u32::MAX), t25, t26, 2u32, t27);
					t23[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t18 = regs2(t23);
			} else {
				t18 = i8c4b0bf47ab15e17(l, lid0, t16, x0, x1, 2u32, t17);
			}
			let t29 = splat(1023u32);
			let t30 = x5 & t29;
			let t31: R<4>;
			let t32 = bits(&t16);
			if t32.count_ones() <= 2 {
				let t33 = words4(x0);
				let t34 = words4(x1);
				let t35 = words2(t18);
				let t36 = words2(t30);
				let mut t37 = [0u32; 16];
				let mut t38 = t32;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = splat64((((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8) as usize as u64);
					let t40 = splat64((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as usize as u64);
					let t41 = splat(t35[j]);
					let t42 = splat(t36[j]);
					let t43 = ic65a01c882b55ec6(l, lid0, splat(u32::MAX), t39, t40, t41, t42, 8u32);
					t37[j] = vgetq_lane_u32::<0>(t43[0]);
					t37[8 + j] = vgetq_lane_u32::<0>(t43[2]);
				}
				t31 = regs4(t37);
			} else {
				t31 = ic65a01c882b55ec6(l, lid0, t16, x0, x1, t18, t30, 8u32);
			}
			x7 = t31;
			let t44 = splat(7u32);
			let t45 = t44 - x6;
			let t46 = t45 * t0;
			let t47: R<2> = lo(t46);
			let t48 = shrv64(splat64(!0u64), t47);
			x8 = t48 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t49 = x9 & splat64(9187201950435737471u64);
			let t50 = t49 + splat64(9187201950435737471u64);
			let t51 = t50 | x9;
			let t52 = !t51;
			x10 = t52 & splat64(9259542123273814144u64);
			let t53 = x10 & x8;
			let t54 = eq64(t53, splat64(0u64));
			let t55 = t16 & t54;
			if any(&t55) {
				let t56 = x7 & splat64(71777214294589695u64);
				let t57 = shr64(x7, 8u64 as u32);
				let t58 = t57 & splat64(71777214294589695u64);
				let t59 = t56 + t58;
				x7 = bsl_w(t55, t59, x7);
				let t60 = x7 & splat64(281470681808895u64);
				let t61 = shr64(x7, 16u64 as u32);
				let t62 = t61 & splat64(281470681808895u64);
				let t63 = t60 + t62;
				x7 = bsl_w(t55, t63, x7);
				let t64 = splat(4294967295u32);
				let t65 = lo(x7) & t64;
				let t66 = shr64(x7, 32u64 as u32);
				let t67 = cat_w(t65, Z2) + t66;
				x7 = bsl_w(t55, t67, x7);
				let t68 = x4 + x7;
				let t69: R<2> = lo(t68);
				res = bsl_r(t55, t69, res);
				live = live & !t55;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t14;
			let mut t70 = live;
			loop {
				let t71 = cle_r(x12, x2);
				t70 = t70 & t71;
				if !any(&t70) { break; }
				let t72: R<4>;
				let t73 = bits(&t70);
				if t73.count_ones() <= 2 {
					let t74 = words4(x0);
					let t75 = words4(x1);
					let t76 = words2(x12);
					let mut t77 = [0u32; 16];
					let mut t78 = t73;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = splat64((((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8) as usize as u64);
						let t80 = splat64((((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8) as usize as u64);
						let t81 = splat(t76[j]);
						let t82 = ida13d297446fe999(l, lid0, splat(u32::MAX), t79, t80, 1u32, t81);
						t77[j] = vgetq_lane_u32::<0>(t82[0]);
						t77[8 + j] = vgetq_lane_u32::<0>(t82[2]);
					}
					t72 = regs4(t77);
				} else {
					t72 = ida13d297446fe999(l, lid0, t70, x0, x1, 1u32, x12);
				}
				let t83 = x11 + t72;
				x11 = bsl_w(t70, t83, x11);
				let t84 = t70 & live;
				let t85 = x12 + t14;
				let t86 = x12;
				x12 = t85;
			}
			let t87: R<2> = lo(x11);
			res = bsl_r(live, t87, res);
			live = live & !live;
		}
	}
	res
}

/// `order_passes_more`.
pub(super) unsafe fn i7a3e84b20c142a8a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x6_92, mut x6_112] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1038529298b061fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	res = iec7ee5e1367fbc14(l, lid0, live, x7, x6_112, x6_92);
	return res;
}

/// `merge_passes_items_n`.
pub(super) unsafe fn i7a7854501f667186(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_36 = Z2;
	let [mut x8, mut x7_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = i027129817c8647d9(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `rel_seal`.
pub(super) unsafe fn i7a90c79964fffb49(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z2;
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	let t6: R<2> = R(core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(65535))));
	let t7: R<2> = lo(x1);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = t8 + splat64(16u64);
	sta_u16(t9, live, t6);
	let t10 = ceq_r(x2, t0);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	let t16 = splat(32u32);
	let t17 = x1 + t16;
	let t18: R<2> = lo(t17);
	let t19 = x0 + cat_w(t18, Z2);
	sta_u32(t19, live, t11);
	let t20 = splat(36u32);
	let t21 = x1 + t20;
	let t22: R<2> = lo(t21);
	let t23 = x0 + cat_w(t22, Z2);
	sta_u32(t23, live, x3);
	let t24 = if7097fcf22841b78(l, lid0, live, x0, x1);
	let t25 = splat(12u32);
	let t26 = x1 + t25;
	let t27: R<2> = lo(t26);
	let t28 = x0 + cat_w(t27, Z2);
	sta_u32(t28, live, t24);
	let t29 = splat(4u32);
	let t30 = x1 + t29;
	let t31: R<2> = lo(t30);
	let t32 = x0 + cat_w(t31, Z2);
	let t33 = lda_u32(t32, live);
	let t34 = splat(1u32);
	let t35 = t33 | t34;
	sta_u32(t32, live, t35);
}

/// `delta_instance`.
pub(super) unsafe fn i7b4ee6ed0a185912(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut R<2>) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = ibf161c3f2e7476e8(l, lid0, splat(u32::MAX), arg5, x1);
	x4 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x4.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		if !((x4.wrapping_add((x5.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t2 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = t2;
	res = x5;
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn i7b686d80dd133358(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		t7 = bsl_r(t8, x3, t7);
	}
	{
		t7 = bsl_r(t9, x2, t7);
	}
	res = t7;
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn i7b7d65021b8a52f8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = i50d6e7488dd080b3(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(336u32);
	let t9 = t8 + t7;
	let t10: R<2> = lo(t9);
	let t11 = t1 + cat_w(t10, Z2);
	res = lda_u32(t11, live);
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i7c02f2a6bc981143(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: R<2>, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z2;
		let t9 = t7 + t8;
		let t10: R<2> = lo(t9);
		let t11 = x0 + cat_w(t10, Z2);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t12], t13);
		let mut t15 = Z2;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat(4u32);
		let t23 = t21 + t22;
		let t24: R<2> = lo(t23);
		let t25 = x0 + cat_w(t24, Z2);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<2> = lo(t28);
	let t30 = x0 + cat_w(t29, Z2);
	sta_u32(t30, live, x5);
	let t31 = splat(20u32);
	let t32 = x1 + t31;
	let t33: R<2> = lo(t32);
	let t34 = x0 + cat_w(t33, Z2);
	sta_u32(t34, live, x4);
	let t35 = splat(24u32);
	let t36 = x1 + t35;
	i50b1cfffbbf9ec63(l, lid0, live, x0, t36, x2, x4, 8u32);
}

/// `kill_less`.
pub(super) unsafe fn i7cd053637021cafb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(a1);
	let t3 = t2 + t1;
	let t4 = ix_on(live, t3);
	x3 = ld_u32(a0 as *const u8, t4, 1);
	let t5 = t0 * x2;
	let t6 = t2 + t5;
	let t7 = ix_on(live, t6);
	x4 = ld_u32(a0 as *const u8, t7, 1);
	let t8 = cne_r(x3, x4);
	let t9 = live & t8;
	{
		let t10 = clt_r(x3, x4);
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11 = t0 * x1;
		let t12 = splat(a2);
		let t13 = t12 + t11;
		let t14 = ix_on(live, t13);
		x5 = ld_u32(a0 as *const u8, t14, 1);
		let t15 = t0 * x2;
		let t16 = t12 + t15;
		let t17 = ix_on(live, t16);
		x6 = ld_u32(a0 as *const u8, t17, 1);
		let t18 = cne_r(x5, x6);
		let t19 = live & t18;
		{
			let t20 = clt_r(x5, x6);
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		if any(&live) {
			let t21 = clt_r(x1, x2);
			res = bsl_r(live, t21, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn i7cfc61b6699ca9a1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1 as u64);
	res = (x3 & (!(x2.wrapping_sub(1u32) as u64))).wrapping_add(((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64) as u64);
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn i7da03fe01ac64df7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		t7 = bsl_r(t8, x2, t7);
	}
	{
		t7 = bsl_r(t9, x3, t7);
	}
	res = t7;
	return res;
}

/// `killed_above`.
pub(super) unsafe fn i7dc8bdaa2fb52037(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i8bb9e9af0643fd1e(l, lid0, t0, x0b.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x0i, x2, x3);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `merge_sketch_items_n`.
pub(super) unsafe fn i7e343eb2609bfc35(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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

/// `layer_get`.
pub(super) unsafe fn i7e4f73617b964587(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(56u64);
	let t1 = lda_u64(t0, live);
	i44c231b308580042(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = ifae7371b4c1011fc(l, lid0, live, t2, x1, x2);
	return res;
}

/// `rows_rel`.
#[inline]
pub(super) unsafe fn i7e9ddf756fd72bc6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `phase_kill`.
pub(super) unsafe fn i7eaf2737e05abc46(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x2;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x3 = lda_u32(t9, live);
	let t10 = iota(x0i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t11, 40);
	x4 = i039e7fb5753b0f34(l, lid0, live, x0b, x0i, t12, x3);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 64);
	let t15 = ix_on(live, t0);
	let t16 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t15, 64);
	let t17 = t5 * x2;
	let t18 = t16 + t17;
	let t19: R<2> = lo(t18);
	let t20 = t14 + cat_w(t19, Z2);
	let t21 = lda_u32(t20, live);
	let t22 = splat(1u32);
	x5 = cne_r(t21, t22);
	let t23 = splat(4294967295u32);
	let t24 = ceq_r(x4, t23);
	let t25 = x5 & t24;
	let t26 = live & t25;
	if any(&t26) {
		i146bee5e3689b34e(l, lid0, t26, x1b, x1i, 2u32);
	}
	let t27 = !x5;
	let t28 = cne_r(x4, t23);
	let t29 = t27 & t28;
	let t30 = live & t29;
	if any(&t30) {
		i146bee5e3689b34e(l, lid0, t30, x1b, x1i, 3u32);
	}
	let mut t31 = Z2;
	let t32 = live & x5;
	let t33 = live & !x5;
	{
		t31 = bsl_r(t32, x4, t31);
	}
	{
		t31 = bsl_r(t33, t23, t31);
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x1b as *const u8, t34, 64);
	let t36 = ix_on(live, t0);
	let t37 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t36, 64);
	let t38 = t5 * x2;
	let t39 = t37 + t38;
	let t40: R<2> = lo(t39);
	let t41 = t35 + cat_w(t40, Z2);
	sta_u32(t41, live, t31);
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i7f280c8feb9524e9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i1af9861180c01ffd(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_pass_scan_items_inner`.
pub(super) unsafe fn i7f36d1f0f11e4bcc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i131cb315b1b13886(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn i7fd47b5494b3ceb3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i3acc2bfc51a32756(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `state_live`.
pub(super) unsafe fn i80154c83341df328(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i4f33b62979af996e(l, lid0, live, x0, x3);
		x4 = i2cfe18fb6c8f90c3(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any(&t5) { break; }
			let t7 = i4f33b62979af996e(l, lid0, t5, x0, x5);
			let t8 = i43e2d23726ae3b3d(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `keys_of`.
pub(super) unsafe fn i803995b7480c73df(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 184]; 8] {
	let mut x1 = [[0u8; 184]; 8];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = iota(x0i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 40);
		let t7 = t6 + splat64(24u64);
		let t8 = lda_u32(t7, t3);
		let t9 = splat(x4);
		let t10 = clt_r(t9, t8);
		t3 = t3 & t10;
		if !any(&t3) { break; }
		let t11 = ix_on(t3, t4);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(t3, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t16: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r])));
		let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		let t24: R<2>;
		let t25 = bits(&t3);
		if t25.count_ones() <= 2 {
			let t26 = words4(t12);
			let t27 = words4(t23);
			let mut t28 = [0u32; 8];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat64((((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8) as usize as u64);
				let t31 = splat64((t27[8 + j] as u64) << 32 | t27[j] as u64);
				let t32 = ieb7c7d5648b11926(l, lid0, splat(u32::MAX), t30, x4, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs2(t28);
		} else {
			t24 = ieb7c7d5648b11926(l, lid0, t3, t12, x4, t23);
		}
		x5 = t24;
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		let mut t33 = t3;
		loop {
			let t34 = splat(x7);
			let t35 = clt_r(t34, x5);
			let t36 = t35 & x6;
			t33 = t33 & t36;
			if !any(&t33) { break; }
			let t37 = ix_on(t33, t1);
			let t38 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t37, 184);
			let t39: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t40: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t41 = cat_w(lo(t39), lo(t40));
			let t42 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t41;
			let t43 = cat_w(lo(t42), hi(t42));
			let t44: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t38[r])));
			let t45: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t38[r])));
			let t46 = cat_w(t44, t45);
			let t47 = t43 + t46;
			let t48 = t47 + splat64((x7 as u64).wrapping_mul(4u64));
			let t49 = lda_u32(t48, t33);
			let t50 = splat(x7);
			let t51 = ceq_r(t49, t50);
			x6 = bsl_r(t33, t51, x6);
			let t52 = t33 & live;
			let t53 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t54 = x3 | x6;
		x3 = bsl_r(t3, t54, x3);
		let t55 = ix_on(t3, t1);
		let t56 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t55, 184);
		let t57 = t56;
		let t58 = splat(1u32);
		let t59 = t56 + t58;
		let t60 = words2(t1);
		stj_u32(t3, t59, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t60[j] as usize * 184));
		let t61: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t62: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t63 = cat_w(lo(t61), lo(t62));
		let t64 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t63;
		let t65 = cat_w(lo(t64), hi(t64));
		let t66: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t57[r])));
		let t67: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t57[r])));
		let t68 = cat_w(t66, t67);
		let t69 = t65 + t68;
		sta_u32(t69, t3, x5);
		let t70 = t3 & live;
		let t71 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t72 = splat(8u32);
	let t73 = cle_r(x2, t72);
	let t74 = !x3;
	let t75 = t73 & t74;
	let t76 = live & t75;
	if any(&t76) {
		x8 = 0u32;
		let mut t77 = t76;
		loop {
			let t78 = splat(x8);
			let t79 = clt_r(t78, x2);
			t77 = t77 & t79;
			if !any(&t77) { break; }
			let t80 = ix_on(t77, t1);
			let t81 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t80, 184);
			let t82: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t83: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t84 = cat_w(lo(t82), lo(t83));
			let t85 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t84;
			let t86 = cat_w(lo(t85), hi(t85));
			let t87: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t81[r])));
			let t88: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t81[r])));
			let t89 = cat_w(t87, t88);
			let t90 = t86 + t89;
			let t91 = t90 + splat64((x8 as u64).wrapping_mul(4u64));
			let t92 = splat(x8);
			sta_u32(t91, t77, t92);
			let t93 = t77 & live;
			let t94 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t95 = ix_on(t76, t1);
		let t96 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t95, 184);
		let t97 = t96;
		let t98 = splat(1u32);
		let t99 = t96 + t98;
		let t100 = words2(t1);
		stj_u32(t76, t99, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t100[j] as usize * 184));
		let t101: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t102: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t103 = cat_w(lo(t101), lo(t102));
		let t104 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t103;
		let t105 = cat_w(lo(t104), hi(t104));
		let t106: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t97[r])));
		let t107: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t97[r])));
		let t108 = cat_w(t106, t107);
		let t109 = t105 + t108;
		sta_u32(t109, t76, x2);
	}
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `src_of`.
pub(super) unsafe fn i8054ef426f3d5374(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z2; 2];
	let [mut x4_8, mut x4_16] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = x4_8 + splat64(344u64);
		let t4: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = ibac6f3f262721009(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 8];
		let t7 = words4(x4_8);
		let t8 = words4(x4_16);
		let t9 = words2(x4_36);
		for j in 0..8 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..8 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(arg0 as usize as u64);
	let t12 = splat(x5_0);
	let t13 = i85bc70d2d1fc67db(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64(424u64);
	let t14 = addrs_w(x4_16, live);
	x4_36 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = i863d58e2cddbc513(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = icead6929ba76b776(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 8];
	let t28 = words4(x4_8);
	let t29 = words4(x4_16);
	let t30 = words2(x4_36);
	for j in 0..8 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..8 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn i810dc434f69899c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = x0 + x1;
	return res;
}

/// `order_passes_items_n`.
pub(super) unsafe fn i8142e770eb11038e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x6_92, mut x6_112, mut x6_120] = [Z2; 3];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1038529298b061fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = ix_on(live, t1);
	let t5 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t4, 128);
	x6_120 = tst_r(t5, t5);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i85bc70d2d1fc67db(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = Z2;
	let t10 = live & x6_120;
	let t11 = live & !x6_120;
	{
		let t12 = Z2;
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let t13: R<2>;
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let t15 = words4(x7);
			let t16 = words2(x6_112);
			let t17 = words2(x6_92);
			let mut t18 = [0u32; 8];
			let mut t19 = t14;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = splat(t16[j]);
				let t22 = splat(t17[j]);
				let t23 = i027129817c8647d9(l, lid0, splat(u32::MAX), t20, t21, t22);
				t18[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t13 = regs2(t18);
		} else {
			t13 = i027129817c8647d9(l, lid0, t11, x7, x6_112, x6_92);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `text_ok`.
pub(super) unsafe fn i814e38c02d515a4e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i8d0de21a9f7d6018(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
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

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i81d4b4ae07135b6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = iac9fa283c5a82b22(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `umax`.
pub(super) unsafe fn i82ac3939e193989a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = cgt_r(x0, x1);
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

/// `clif_t_hop`.
pub(super) unsafe fn i82fb0a6a0a57f8c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn i83ca22b862da3da8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i95d7b8db07c4bcf7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn i85bc70d2d1fc67db(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ia1d78e6de763232e(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `n_add`.
pub(super) unsafe fn i85c279888c4e1613(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

