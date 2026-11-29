//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `order_open_items_inner`.
pub(super) unsafe fn icbbc49be5f63586f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i85bfa35a41566860(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn icc7e918b5a64ed6d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = iafa0e7272e655374(l, lid0, live, x0, &mut (*x1), x2);
	res = i3c1851df4247acf3(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn iccb433f8e3c5766b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(24u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = x0 + splat64_n(8u64);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u64_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = x0 + splat64_n(32u64);
	let t7 = ib0ba069120a74766(l, lid0, live, t5, t6, x1);
	let t8 = splat_n(4u32);
	let t9 = t8 * t7;
	let t10 = splat_n(336u32);
	let t11 = t10 + t9;
	let t12: R<2> = lo_n(t11);
	let t13 = t2 + cat_w_n(t12, Z2);
	let t14 = addrs_w_n(t13, live);
	res = ldj_u32_n(|j| (t14[j] as *const u8) as *const u8);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn icd0f4627a45f9b58(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat_n(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64_n(0i64 as u64);
		t5 = bsl_w_n(t6, t8, t5);
	}
	if any_n(&t7) {
		let t9 = ix_on_n(t7, t0);
		let t10 = ld_u32_n(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = ia88c55366042daa9(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w_n(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn icd7f2d6a95613d2b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<4>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x1i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x1b as *const u8, t1, 64);
	let t3 = t2 + splat64_n(8u64);
	let t4 = addrs_w_n(t3, live);
	x4 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t5 = Z2;
	x5 = t5;
	x6 = t5;
	let t6 = ceq_r(x4, t5);
	let t7 = live & t6;
	if any_n(&t7) {
		let t8 = icb5ef88dc7db2250(l, lid0, t7, x2);
		let t9 = id636453c870f835d(l, lid0, t7, x2, t8);
		x5 = bsl_r(t7, t9, x5);
		let t10 = i271e05f276ffb34c(l, lid0, t7, x2);
		let t11 = id636453c870f835d(l, lid0, t7, x2, t10);
		x6 = bsl_r(t7, t11, x6);
		let t12 = x2 + splat64_n(360u64);
		sta_u32_n(t12, t7, x5);
		let t13 = x2 + splat64_n(364u64);
		sta_u32_n(t13, t7, x6);
		let t14 = i68e51a3a3fe798a6(l, lid0, t7, x2);
		let t15 = id636453c870f835d(l, lid0, t7, x2, t14);
		let t16 = x2 + splat64_n(368u64);
		sta_u32_n(t16, t7, t15);
		let t17 = ix_on_n(t7, t0);
		let t18 = ld_u64_n(x1b as *const u8, t17, 64);
		let t19 = t18 + splat64_n(40u64);
		let t20 = addrs_w_n(t19, t7);
		let t21 = ldj_u64_n(|j| (t20[j] as *const u8) as *const u8);
		let t22 = x2 + splat64_n(376u64);
		sta_u64_n(t22, t7, t21);
		let t23 = x2 + splat64_n(332u64);
		let t24 = splat_n(2u32);
		sta_u32_n(t23, t7, t24);
	}
	let t25 = eq64_n(x3, splat64_n(0u64));
	let t26 = live & t25;
	{
		live = live & !t26;
	}
	if any_n(&live) {
		let t27 = x3 + splat64_n(320u64);
		let t28 = splat64_n(48u64);
		sta_u64_n(t27, live, t28);
		let t29 = x3 + splat64_n(328u64);
		let t30 = cat_w_n(lo_n(x4), Z2);
		sta_u64_n(t29, live, t30);
		let t31 = i664ac232a0ea22b6(l, lid0, live, x1b, x1i);
		let t32 = x3 + splat64_n(336u64);
		let t33 = cat_w_n(lo_n(t31), Z2);
		sta_u64_n(t32, live, t33);
		let t34 = x3 + splat64_n(344u64);
		let t35 = cat_w_n(lo_n(x5), Z2);
		sta_u64_n(t34, live, t35);
		let t36 = x3 + splat64_n(352u64);
		let t37 = cat_w_n(lo_n(x6), Z2);
		sta_u64_n(t36, live, t37);
		let t38 = ceq_r(x4, t5);
		let mut t39 = Z4;
		let t40 = live & t38;
		let t41 = live & !t38;
		if any_n(&t40) {
			let t42 = iota_n(x0i);
			let t43 = ix_on_n(t40, t42);
			let t44 = ld_u64_n(x0b as *const u8, t43, 40);
			let t45 = ix_on_n(t40, t42);
			let t46 = ld_u32_n(x0b.wrapping_add(32u64 as usize) as *const u8, t45, 40);
			let t47: R<2> = lo_n(x5);
			let t48: R<2> = lo_n(x6);
			let t49 = cat_w_n(t47, Z2) + cat_w_n(t48, Z2);
			let t50: R<4>;
			let t51 = bits_n(&t40);
			if t51.count_ones() <= 2 {
				let t52 = words4(t44);
				let t53 = words2(t46);
				let t54 = words4(t49);
				let mut t55 = [0u32; 16];
				let mut t56 = t51;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = splat64_n((((t52[8 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8) as usize as u64);
					let t58 = splat_n(t53[j]);
					let t59 = splat64_n((t54[8 + j] as u64) << 32 | t54[j] as u64);
					let t60 = i36d709deb2d90c18(l, lid0, splat_n(u32::MAX), t57, t58, t59);
					t55[j] = vgetq_lane_u32::<0>(t60[0]);
					t55[8 + j] = vgetq_lane_u32::<0>(t60[2]);
				}
				t50 = regs4(t55);
			} else {
				t50 = i36d709deb2d90c18(l, lid0, t40, t44, t46, t49);
			}
			t39 = bsl_w_n(t40, t50, t39);
		}
		{
			let t61 = splat64_n(0u64);
			t39 = bsl_w_n(t41, t61, t39);
		}
		let t62 = x3 + splat64_n(360u64);
		sta_u64_n(t62, live, t39);
	}
}

/// `sk_rho`.
pub(super) unsafe fn icdecb7ce71921e31(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> u32 {
	let mut x2: u32 = 0;
	let mut x1 = Z16;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = 0u32;
	loop {
		let t1 = x1 & splat64(9223372036854775808u64);
		let t2 = eq64(t1, splat64(0u64));
		let t3 = t2 & live;
		if !any(&t3) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `names_of`.
pub(super) unsafe fn ice139db1868f9928(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any_n(&live) { return res; }
	x2 = ib16d8e7ba418c146(l, lid0, live, x0, x1);
	let t0 = i386889471733000c(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat_n(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat_n(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t8 = iota_n(0u32);
	let t9 = words2(t8);
	stj_u8_n(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on_n(live, t8);
	let t11 = ld_u8_n((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = live & !t12;
	let mut t14: R<2> = t12;
	if any_n(&t13) {
		let t15 = splat_n(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = t13 & t16;
		let mut t18: R<2> = t16;
		if any_n(&t17) {
			let t19 = ifdad620536fd2893(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	let t21 = words2(t8);
	stj_u8_n(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = i2889471a1aa42940(l, lid0, live, x0, x1, (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
	let t23: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r])));
	let t24 = words2(t8);
	stj_u8_n(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `row_blob`.
pub(super) unsafe fn ice1c2b4555d6fcc9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<4>, x3: R<2>, x4: u32, x5b: *const u8, x5i: u32) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat_n(x4.wrapping_add(x7));
		let t1 = i64ca4bf1e36de82e(l, lid0, live, x2, x3, t0);
		let t2 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t2] = bsl_w_n(live, t1, x6[t2]);
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i3f870b79ad2710da(l, lid0, live, arg0, x1, &mut x6, x5b, x5i);
	return res;
}

/// `claim`.
pub(super) unsafe fn ice3c2905909b07c4(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat_n((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat_n(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any_n(&t0) { break; }
		let t2 = x5 + x3;
		let t3 = splat_n(1u32);
		let t4 = t2 - t3;
		let t5 = x3 - t3;
		let t6 = !t5;
		x6 = t4 & t6;
		let t7: R<2> = lo_n(x6);
		let t8: R<2> = lo_n(x2);
		let t9 = cat_w_n(t7, Z2) + cat_w_n(t8, Z2);
		let t10 = i94690c4697a53d62(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat_n(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any_n(&t14) {
			let t15 = x6 + x2;
			let t16 = splat64_n(x4 as usize as u64);
			x7 = i524540f4dd796ff5(l, lid0, t14, t16, x5, t15);
			let t17 = ceq_r(x7, x5);
			let t18 = t14 & t17;
			{
				res = bsl_r(t18, x6, res);
				live = live & !t18;
			}
			let t19 = t14 & live;
			if any_n(&t19) {
				x5 = x7;
			}
		}
		let t20 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `src_rank`.
pub(super) unsafe fn icf7bfadbfa04391e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat_n(!63u32);
	x3 = x2 & t0;
	let t1 = splat_n(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any_n(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any_n(&t11) {
			let t13 = i01fe443dfaa5cc32(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat_n(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat_n(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn icf89752611189fbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x6 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = splat64_n(0u64);
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat_n(x4);
	x5 = i7dcf4d531fbced04(l, lid0, live, x0, x3, t0);
	let t1 = x0 + x5;
	let t2 = addrs_w_n(t1, live);
	x6 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	res = x6;
	return res;
}

/// `consolidate_sketch_items_inner`.
pub(super) unsafe fn icfe22235748eeac7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i7403b19b4e364130(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_seal_items_inner`.
pub(super) unsafe fn id002f2c62f80bc70(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = ie31de40afd9a0f2b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `keys_of`.
pub(super) unsafe fn id058d267485aff29(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 184]; 8] {
	let mut x1 = [[0u8; 184]; 8];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	if !any_n(&live) { return res; }
	let t0 = Z2;
	let t1 = iota_n(0u32);
	let t2 = words2(t1);
	stj_u32_n(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = if42ccfb65eb1e3be(l, lid0, live, x0b, x0i);
	x3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = iota_n(x0i);
		let t5 = ix_on_n(t3, t4);
		let t6 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 40);
		let t7 = t6 + splat64_n(24u64);
		let t8 = addrs_w_n(t7, t3);
		let t9 = ldj_u32_n(|j| (t8[j] as *const u8) as *const u8);
		let t10 = splat_n(x4);
		let t11 = clt_r(t10, t9);
		t3 = t3 & t11;
		if !any_n(&t3) { break; }
		let t12 = ix_on_n(t3, t4);
		let t13 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 40);
		let t14 = ix_on_n(t3, t1);
		let t15 = ld_u32_n((x1.as_mut_ptr() as *const u8) as *const u8, t14, 184);
		let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t18 = cat_w_n(lo_n(t16), lo_n(t17));
		let t19 = splat64_n((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t18;
		let t20 = cat_w_n(lo_n(t19), hi_n(t19));
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t15[r])));
		let t22: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t15[r])));
		let t23 = cat_w_n(t21, t22);
		let t24 = t20 + t23;
		x5 = i4706099bf0f90c7a(l, lid0, t3, t13, x4, t24);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		let mut t25 = t3;
		loop {
			let t26 = splat_n(x7);
			let t27 = clt_r(t26, x5);
			let t28 = t27 & x6;
			t25 = t25 & t28;
			if !any_n(&t25) { break; }
			let t29 = ix_on_n(t25, t1);
			let t30 = ld_u32_n((x1.as_mut_ptr() as *const u8) as *const u8, t29, 184);
			let t31: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t32: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t33 = cat_w_n(lo_n(t31), lo_n(t32));
			let t34 = splat64_n((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t33;
			let t35 = cat_w_n(lo_n(t34), hi_n(t34));
			let t36: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t30[r])));
			let t37: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t30[r])));
			let t38 = cat_w_n(t36, t37);
			let t39 = t35 + t38;
			let t40 = t39 + splat64_n((x7 as u64).wrapping_mul(4u64));
			let t41 = addrs_w_n(t40, t25);
			let t42 = ldj_u32_n(|j| (t41[j] as *const u8) as *const u8);
			let t43 = splat_n(x7);
			let t44 = ceq_r(t42, t43);
			x6 = bsl_r(t25, t44, x6);
			let t45 = t25 & live;
			let t46 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t47 = x3 | x6;
		x3 = bsl_r(t3, t47, x3);
		let t48 = ix_on_n(t3, t1);
		let t49 = ld_u32_n((x1.as_mut_ptr() as *const u8) as *const u8, t48, 184);
		let t50 = t49;
		let t51 = splat_n(1u32);
		let t52 = t49 + t51;
		let t53 = words2(t1);
		stj_u32_n(t3, t52, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 184));
		let t54: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t55: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t56 = cat_w_n(lo_n(t54), lo_n(t55));
		let t57 = splat64_n((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t56;
		let t58 = cat_w_n(lo_n(t57), hi_n(t57));
		let t59: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t50[r])));
		let t60: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t50[r])));
		let t61 = cat_w_n(t59, t60);
		let t62 = t58 + t61;
		sta_u32_n(t62, t3, x5);
		let t63 = t3 & live;
		let t64 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t65 = splat_n(8u32);
	let t66 = cle_r(x2, t65);
	let t67 = !x3;
	let t68 = t66 & t67;
	let t69 = live & t68;
	if any_n(&t69) {
		x8 = 0u32;
		let mut t70 = t69;
		loop {
			let t71 = splat_n(x8);
			let t72 = clt_r(t71, x2);
			t70 = t70 & t72;
			if !any_n(&t70) { break; }
			let t73 = ix_on_n(t70, t1);
			let t74 = ld_u32_n((x1.as_mut_ptr() as *const u8) as *const u8, t73, 184);
			let t75: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t76: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t77 = cat_w_n(lo_n(t75), lo_n(t76));
			let t78 = splat64_n((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t77;
			let t79 = cat_w_n(lo_n(t78), hi_n(t78));
			let t80: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t74[r])));
			let t81: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t74[r])));
			let t82 = cat_w_n(t80, t81);
			let t83 = t79 + t82;
			let t84 = t83 + splat64_n((x8 as u64).wrapping_mul(4u64));
			let t85 = splat_n(x8);
			sta_u32_n(t84, t70, t85);
			let t86 = t70 & live;
			let t87 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t88 = ix_on_n(t69, t1);
		let t89 = ld_u32_n((x1.as_mut_ptr() as *const u8) as *const u8, t88, 184);
		let t90 = t89;
		let t91 = splat_n(1u32);
		let t92 = t89 + t91;
		let t93 = words2(t1);
		stj_u32_n(t69, t92, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t93[j] as usize * 184));
		let t94: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t95: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t96 = cat_w_n(lo_n(t94), lo_n(t95));
		let t97 = splat64_n((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t96;
		let t98 = cat_w_n(lo_n(t97), hi_n(t97));
		let t99: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t90[r])));
		let t100: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t90[r])));
		let t101 = cat_w_n(t99, t100);
		let t102 = t98 + t101;
		sta_u32_n(t102, t69, x2);
	}
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn id209931de3e56fec(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = x0 + x1;
	let t1 = splat_n(7u32);
	let t2 = lo_n(t0) & t1;
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = x0 + x1;
		sta_u64_n(t7, t6, x2);
	}
	let t8 = live & !t5;
	{
		ieb7f078299bf7eb1(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

/// `text_unicode`.
pub(super) unsafe fn id20dda5e3227bbb3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u64_n(x0b as *const u8, t4, 56);
	let t6: R<2> = lo_n(x2);
	let t7 = t5 + cat_w_n(t6, Z2);
	let t8 = addrs_w_n(t7, live);
	let t9 = ldj_u8_n(|j| (t8[j] as *const u8) as *const u8);
	let t10 = splat_n(123i32 as u32);
	let t11 = ceq_r(t9, t10);
	let t12 = t3 & t11;
	let t13 = live & t12;
	if any_n(&t13) {
		let t14 = splat_n(1u32);
		let t15 = x2 + t14;
		x3 = bsl_r(t13, t15, x3);
		x4 = bsl_r(t13, x3, x4);
		let mut t16 = t13;
		loop {
			let t17 = bits_n(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = words2(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words2(x4);
					t22[j] = x4_j as u32;
					x4 = regs2(t22);
				}
				break;
			}
			let t23 = ix_on_n(t16, t0);
			let t24 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 56);
			let t25 = clt_r(x4, t24);
			let t26 = ix_on_n(t16, t0);
			let t27 = ld_u64_n(x0b as *const u8, t26, 56);
			let t28: R<2> = lo_n(x4);
			let t29 = t27 + cat_w_n(t28, Z2);
			let t30 = addrs_w_n(t29, t16);
			let t31 = ldj_u8_n(|j| (t30[j] as *const u8) as *const u8);
			let t32 = splat_n(125i32 as u32);
			let t33 = cne_r(t31, t32);
			let t34 = t25 & t33;
			t16 = t16 & t34;
			if !any_n(&t16) { break; }
			let t35 = t16 & live;
			let t36 = x4;
			x4 = x4 - t35;
		}
		let t37 = ix_on_n(t13, t0);
		let t38 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 56);
		let t39 = clt_r(x4, t38);
		let mut t40 = Z2;
		let t41 = t13 & t39;
		let t42 = t13 & !t39;
		{
			let t43 = x4 + t14;
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, x4, t40);
		}
		x5 = bsl_r(t13, t40, x5);
	}
	let t44 = live & !t12;
	if any_n(&t44) {
		x3 = bsl_r(t44, x2, x3);
		let t45 = ix_on_n(t44, t0);
		let t46 = ld_u64_n(x0b as *const u8, t45, 56);
		let t47 = ix_on_n(t44, t0);
		let t48 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 56);
		let t49 = i678da9e51b2a9f71(l, lid0, t44, t46, x2, t48, 4u32);
		x5 = bsl_r(t44, t49, x5);
		x4 = bsl_r(t44, t49, x4);
		let t50 = splat_n(4294967295u32);
		let t51 = ceq_r(x4, t50);
		let t52 = t44 & t51;
		{
			res = bsl_r(t52, t50, res);
			live = live & !t52;
		}
	}
	if any_n(&live) {
		let t53 = ix_on_n(live, t0);
		let t54 = ld_u64_n(x0b as *const u8, t53, 56);
		x6 = ia541472ef2e68ac1(l, lid0, live, t54, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t55 = splat_n(4294967295u32);
		let t56 = ceq_r(x6, t55);
		let t57 = live & t56;
		{
			res = bsl_r(t57, t55, res);
			live = live & !t57;
		}
		if any_n(&live) {
			let t58 = splat_n(55296u32);
			let t59 = cge_r(x6, t58);
			let t60 = splat_n(56320u32);
			let t61 = clt_r(x6, t60);
			let t62 = t59 & t61;
			let t63 = splat_n(1u32);
			let t64 = x5 + t63;
			let t65 = ix_on_n(live, t0);
			let t66 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t65, 56);
			let t67 = clt_r(t64, t66);
			let t68 = t62 & t67;
			let t69 = ix_on_n(live, t0);
			let t70 = ld_u64_n(x0b as *const u8, t69, 56);
			let t71: R<2> = lo_n(x5);
			let t72 = t70 + cat_w_n(t71, Z2);
			let t73 = addrs_w_n(t72, live);
			let t74 = ldj_u8_n(|j| (t73[j] as *const u8) as *const u8);
			let t75 = splat_n(92i32 as u32);
			let t76 = ceq_r(t74, t75);
			let t77 = t68 & t76;
			let t78 = ix_on_n(live, t0);
			let t79 = ld_u64_n(x0b as *const u8, t78, 56);
			let t80 = x5 + t63;
			let t81: R<2> = lo_n(t80);
			let t82 = t79 + cat_w_n(t81, Z2);
			let t83 = addrs_w_n(t82, live);
			let t84 = ldj_u8_n(|j| (t83[j] as *const u8) as *const u8);
			let t85 = splat_n(117i32 as u32);
			let t86 = ceq_r(t84, t85);
			let t87 = t77 & t86;
			let t88 = live & t87;
			if any_n(&t88) {
				let t89 = ix_on_n(t88, t0);
				let t90 = ld_u64_n(x0b as *const u8, t89, 56);
				let t91 = splat_n(2u32);
				let t92 = x5 + t91;
				let t93 = ix_on_n(t88, t0);
				let t94 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t93, 56);
				x7 = i678da9e51b2a9f71(l, lid0, t88, t90, t92, t94, 4u32);
				let t95 = ceq_r(x7, t55);
				let mut t96 = Z2;
				let t97 = t88 & t95;
				let t98 = t88 & !t95;
				{
					t96 = bsl_r(t97, t55, t96);
				}
				if any_n(&t98) {
					let t99 = ix_on_n(t98, t0);
					let t100 = ld_u64_n(x0b as *const u8, t99, 56);
					let t101 = x5 + t91;
					let t102: R<2>;
					let t103 = bits_n(&t98);
					if t103.count_ones() <= 2 {
						let t104 = words4(t100);
						let t105 = words2(t101);
						let t106 = words2(x7);
						let mut t107 = [0u32; 8];
						let mut t108 = t103;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = splat64_n((((t104[8 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8) as usize as u64);
							let t110 = splat_n(t105[j]);
							let t111 = splat_n(t106[j]);
							let t112 = ia541472ef2e68ac1(l, lid0, splat_n(u32::MAX), t109, t110, t111);
							t107[j] = vgetq_lane_u32::<0>(t112[0]);
						}
						t102 = regs2(t107);
					} else {
						t102 = ia541472ef2e68ac1(l, lid0, t98, t100, t101, x7);
					}
					t96 = bsl_r(t98, t102, t96);
				}
				x8 = t96;
				let t113 = cge_r(x8, t60);
				let t114 = splat_n(57344u32);
				let t115 = clt_r(x8, t114);
				let t116 = t113 & t115;
				let t117 = t88 & t116;
				if any_n(&t117) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t117, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t118 = x6 - t58;
					let t119: R<2> = R(core::array::from_fn(|r| vshlq_u32(t118[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t120 = splat_n(65536u32);
					let t121 = t120 + t119;
					let t122 = x8 - t60;
					let t123 = t121 + t122;
					res = bsl_r(t117, t123, res);
					live = live & !t117;
				}
			}
			if any_n(&live) {
				let t124 = i87c4c6a6821a6a4b(l, lid0, live, x6);
				let mut t125 = Z2;
				let t126 = live & t124;
				let t127 = live & !t124;
				{
					t125 = bsl_r(t126, x6, t125);
				}
				{
					t125 = bsl_r(t127, t55, t125);
				}
				res = bsl_r(live, t125, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn id2280c51f12fa005(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 32];
	let mut x27 = [[0u8; 24]; 32];
	let mut x28 = [[0u8; 24]; 32];
	let mut x34 = [[0u8; 64]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x35: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [Z8; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [Z16; 6];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x18, splat(u32::MAX));
	x19 = x15_0 as u32;
	x20 = t0;
	x21 = i112ab5d1cad8a56e(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t25 = splat64(0u64);
	x23 = t25;
	x24 = 0u32;
	loop {
		let t26 = splat(x24);
		let t27 = clt_r(t26, x21);
		if !any(&t27) { break; }
		x25 = x9.wrapping_add(x24);
		let t28 = iota(x25);
		let t29 = clt_r(t28, x21);
		let mut t30: R<8> = t29;
		if any(&t29) {
			let t31 = i692add01555605f3(l, lid0, t29, x16, t28);
			let t32 = splat(0i32 as u32);
			let t33: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t32[r]))));
			t30 = bsl_r(t29, t33, t30);
		}
		x29 = t30;
		x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x29) {
			let t34 = x26.as_mut_ptr() as *const u8;
			let t35 = n32(x29, 0);
			let t36 = if any_n(&t35) { ice1c2b4555d6fcc9(l, lid0, t35, arg0, x19, n64(x16, 0), n32(t28, 0), x15_12, t34, 0u32) } else { Z2 };
			let t37 = n32(x29, 1);
			let t38 = if any_n(&t37) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(8u32), t37, arg0, x19, n64(x16, 1), n32(t28, 1), x15_12, t34, 0u32.wrapping_add(8u32)) } else { Z2 };
			let t39 = n32(x29, 2);
			let t40 = if any_n(&t39) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(16u32), t39, arg0, x19, n64(x16, 2), n32(t28, 2), x15_12, t34, 0u32.wrapping_add(16u32)) } else { Z2 };
			let t41 = n32(x29, 3);
			let t42 = if any_n(&t41) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(24u32), t41, arg0, x19, n64(x16, 3), n32(t28, 3), x15_12, t34, 0u32.wrapping_add(24u32)) } else { Z2 };
			let t43 = j32([t36, t38, t40, t42]);
			x30 = bsl_r(x29, t43, x30);
			let t44 = x27.as_mut_ptr() as *const u8;
			let t45 = n32(x29, 0);
			let t46 = if any_n(&t45) { ice1c2b4555d6fcc9(l, lid0, t45, arg0, x19, n64(x16, 0), n32(t28, 0), x15_16, t44, 0u32) } else { Z2 };
			let t47 = n32(x29, 1);
			let t48 = if any_n(&t47) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(8u32), t47, arg0, x19, n64(x16, 1), n32(t28, 1), x15_16, t44, 0u32.wrapping_add(8u32)) } else { Z2 };
			let t49 = n32(x29, 2);
			let t50 = if any_n(&t49) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(16u32), t49, arg0, x19, n64(x16, 2), n32(t28, 2), x15_16, t44, 0u32.wrapping_add(16u32)) } else { Z2 };
			let t51 = n32(x29, 3);
			let t52 = if any_n(&t51) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(24u32), t51, arg0, x19, n64(x16, 3), n32(t28, 3), x15_16, t44, 0u32.wrapping_add(24u32)) } else { Z2 };
			let t53 = j32([t46, t48, t50, t52]);
			let t54 = t53 & x30;
			x30 = bsl_r(x29, t54, x30);
			let t55 = x28.as_mut_ptr() as *const u8;
			let t56 = n32(x29, 0);
			let t57 = if any_n(&t56) { ice1c2b4555d6fcc9(l, lid0, t56, arg0, x19, n64(x16, 0), n32(t28, 0), x15_20, t55, 0u32) } else { Z2 };
			let t58 = n32(x29, 1);
			let t59 = if any_n(&t58) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(8u32), t58, arg0, x19, n64(x16, 1), n32(t28, 1), x15_20, t55, 0u32.wrapping_add(8u32)) } else { Z2 };
			let t60 = n32(x29, 2);
			let t61 = if any_n(&t60) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(16u32), t60, arg0, x19, n64(x16, 2), n32(t28, 2), x15_20, t55, 0u32.wrapping_add(16u32)) } else { Z2 };
			let t62 = n32(x29, 3);
			let t63 = if any_n(&t62) { ice1c2b4555d6fcc9(l, lid0.wrapping_add(24u32), t62, arg0, x19, n64(x16, 3), n32(t28, 3), x15_20, t55, 0u32.wrapping_add(24u32)) } else { Z2 };
			let t64 = j32([t57, t59, t61, t63]);
			let t65 = t64 & x30;
			x30 = bsl_r(x29, t65, x30);
		}
		let mut t66 = Z8;
		let t67 = !x30;
		{
			let t68 = splat(1u32);
			t66 = bsl_r(x30, t68, t66);
		}
		{
			t66 = bsl_r(t67, t0, t66);
		}
		let t69 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t66, x9, x10, arg8);
		let t70 = iota(0u32);
		x31_0 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 8);
		x31_4 = ld_u32((t69.as_ptr() as *const u8).wrapping_add(4) as *const u8, t70, 8);
		let t71 = !x30;
		let t72 = x29 & t71;
		let mut t73 = Z16;
		let t74 = !t72;
		{
			let t75 = cat_w(lo(t28), Z8);
			t73 = bsl_w(t72, t75, t73);
		}
		{
			let t76 = splat64(9223372036854775807u64);
			t73 = bsl_w(t74, t76, t73);
		}
		x32 = i047d636c8588242a(l, lid0, 1u32, t73, x9, x10, arg8);
		let t77 = lt64(x32, x22);
		let mut t78 = Z16;
		let t79 = !t77;
		{
			t78 = bsl_w(t77, x32, t78);
		}
		{
			t78 = bsl_w(t79, x22, t78);
		}
		x22 = t78;
		let mut t80 = Z16;
		let t81 = !x30;
		if any(&x30) {
			let t82 = ix_on(x30, t70);
			let t83 = ld_u64((x28.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
			let t84 = splat(8u32);
			let (mut t85xl, mut t85xh, mut t85yl, mut t85yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
			vst1q_u32(t85xl.as_mut_ptr().add(0), t83[0]); vst1q_u32(t85xh.as_mut_ptr().add(0), t83[8]); vst1q_u32(t85yl.as_mut_ptr().add(0), t84[0]); vst1q_u32(t85yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t85xl.as_mut_ptr().add(4), t83[1]); vst1q_u32(t85xh.as_mut_ptr().add(4), t83[9]); vst1q_u32(t85yl.as_mut_ptr().add(4), t84[1]); vst1q_u32(t85yh.as_mut_ptr().add(4), Z);
			vst1q_u32(t85xl.as_mut_ptr().add(8), t83[2]); vst1q_u32(t85xh.as_mut_ptr().add(8), t83[10]); vst1q_u32(t85yl.as_mut_ptr().add(8), t84[2]); vst1q_u32(t85yh.as_mut_ptr().add(8), Z);
			vst1q_u32(t85xl.as_mut_ptr().add(12), t83[3]); vst1q_u32(t85xh.as_mut_ptr().add(12), t83[11]); vst1q_u32(t85yl.as_mut_ptr().add(12), t84[3]); vst1q_u32(t85yh.as_mut_ptr().add(12), Z);
			vst1q_u32(t85xl.as_mut_ptr().add(16), t83[4]); vst1q_u32(t85xh.as_mut_ptr().add(16), t83[12]); vst1q_u32(t85yl.as_mut_ptr().add(16), t84[4]); vst1q_u32(t85yh.as_mut_ptr().add(16), Z);
			vst1q_u32(t85xl.as_mut_ptr().add(20), t83[5]); vst1q_u32(t85xh.as_mut_ptr().add(20), t83[13]); vst1q_u32(t85yl.as_mut_ptr().add(20), t84[5]); vst1q_u32(t85yh.as_mut_ptr().add(20), Z);
			vst1q_u32(t85xl.as_mut_ptr().add(24), t83[6]); vst1q_u32(t85xh.as_mut_ptr().add(24), t83[14]); vst1q_u32(t85yl.as_mut_ptr().add(24), t84[6]); vst1q_u32(t85yh.as_mut_ptr().add(24), Z);
			vst1q_u32(t85xl.as_mut_ptr().add(28), t83[7]); vst1q_u32(t85xh.as_mut_ptr().add(28), t83[15]); vst1q_u32(t85yl.as_mut_ptr().add(28), t84[7]); vst1q_u32(t85yh.as_mut_ptr().add(28), Z);
			for j in 0..32 { let q = (((t85xh[j] as u64) << 32 | t85xl[j] as u64) as u64).checked_div(((t85yh[j] as u64) << 32 | t85yl[j] as u64) as u64).unwrap_or(0) as u64; t85xl[j] = q as u32; t85xh[j] = (q >> 32) as u32; }
			let t86: R<8> = R([vld1q_u32(t85xl.as_ptr().add(0)), vld1q_u32(t85xl.as_ptr().add(4)), vld1q_u32(t85xl.as_ptr().add(8)), vld1q_u32(t85xl.as_ptr().add(12)), vld1q_u32(t85xl.as_ptr().add(16)), vld1q_u32(t85xl.as_ptr().add(20)), vld1q_u32(t85xl.as_ptr().add(24)), vld1q_u32(t85xl.as_ptr().add(28))]);
			let t87: R<8> = R([vld1q_u32(t85xh.as_ptr().add(0)), vld1q_u32(t85xh.as_ptr().add(4)), vld1q_u32(t85xh.as_ptr().add(8)), vld1q_u32(t85xh.as_ptr().add(12)), vld1q_u32(t85xh.as_ptr().add(16)), vld1q_u32(t85xh.as_ptr().add(20)), vld1q_u32(t85xh.as_ptr().add(24)), vld1q_u32(t85xh.as_ptr().add(28))]);
			let t88 = cat_w(t86, t87);
			t80 = bsl_w(x30, t88, t80);
		}
		{
			t80 = bsl_w(t81, t25, t80);
		}
		let t89 = i047d636c8588242a(l, lid0, 0u32, t80, x9, x10, arg8);
		x23 = x23 + t89;
		if any(&x30) {
			x33 = x20 + x31_0;
			let t90 = words8(x30);
			for j in 0..32 { if t90[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t91 = splat(x15_8);
			let t92 = i3030b5bb4997407d(l, lid0, x30, x16, t28, t91);
			let t93 = words8(t70);
			stj_u64(x30, t92, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t93[j] as usize * 64));
			let t94 = ix_on(x30, t70);
			let t95 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t94, 24);
			let t96 = cat_w(lo(t95), Z8);
			let t97 = words8(t70);
			stj_u64(x30, t96, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t97[j] as usize * 64));
			let t98 = ix_on(x30, t70);
			let t99 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t98, 24);
			let t100 = cat_w(lo(t99), Z8);
			let t101 = words8(t70);
			stj_u64(x30, t100, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t101[j] as usize * 64));
			let t102 = ix_on(x30, t70);
			let t103 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t102, 24);
			let t104 = cat_w(lo(t103), Z8);
			let t105 = words8(t70);
			stj_u64(x30, t104, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t105[j] as usize * 64));
			let t106 = ix_on(x30, t70);
			let t107 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t106, 24);
			let t108 = words8(t70);
			stj_u64(x30, t107, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t108[j] as usize * 64));
			let t109 = ix_on(x30, t70);
			let t110 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t109, 24);
			let t111 = words8(t70);
			stj_u64(x30, t110, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t111[j] as usize * 64));
			let t112 = ix_on(x30, t70);
			let t113 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t112, 24);
			let t114 = words8(t70);
			stj_u64(x30, t113, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t114[j] as usize * 64));
			let t115 = ix_on(x30, t70);
			let t116 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t115, 24);
			let t117 = words8(t70);
			stj_u64(x30, t116, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t117[j] as usize * 64));
			x35 = 0u32;
			loop {
				if !(x35 < 8u32) { break; }
				let t118 = ix_on(x30, t70);
				let t119 = ld_u64((x34.as_mut_ptr() as *const u8).wrapping_add((x35 as u64).wrapping_mul(8u64) as usize) as *const u8, t118, 64);
				let t120 = splat(8u32);
				let t121 = t120 * x33;
				let t122 = splat(x35);
				let t123 = t121 + t122;
				let t124 = t120 * t123;
				let t125 = splat(352u32);
				let t126 = t125 + t124;
				let t127: R<8> = lo(t126);
				let t128 = x17 + cat_w(t127, Z8);
				sta_u64(t128, x30, t119);
				let t129 = x35;
				x35 = x35.wrapping_add(1u32);
			}
			let t130 = splat(3u32);
			let t131 = t130 * x33;
			let t132 = ix_on(x30, t70);
			let t133 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t132, 24);
			let t134: R<8> = lo(t133);
			let t135 = shl64(cat_w(t134, Z8), 32u64 as u32);
			let t136 = ix_on(x30, t70);
			let t137 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t136, 24);
			let t138 = t135 | t137;
			let t139 = n32(x30, 0);
			if any_n(&t139) { i1d47310ff8bf585e(l, lid0, t139, n64(x18, 0), n32(t131, 0), n64(t138, 0)); }
			let t140 = n32(x30, 1);
			if any_n(&t140) { i1d47310ff8bf585e(l, lid0.wrapping_add(8u32), t140, n64(x18, 1), n32(t131, 1), n64(t138, 1)); }
			let t141 = n32(x30, 2);
			if any_n(&t141) { i1d47310ff8bf585e(l, lid0.wrapping_add(16u32), t141, n64(x18, 2), n32(t131, 2), n64(t138, 2)); }
			let t142 = n32(x30, 3);
			if any_n(&t142) { i1d47310ff8bf585e(l, lid0.wrapping_add(24u32), t142, n64(x18, 3), n32(t131, 3), n64(t138, 3)); }
			let t143 = t130 * x33;
			let t144 = splat(1u32);
			let t145 = t143 + t144;
			let t146 = ix_on(x30, t70);
			let t147 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t146, 24);
			let t148: R<8> = lo(t147);
			let t149 = shl64(cat_w(t148, Z8), 32u64 as u32);
			let t150 = ix_on(x30, t70);
			let t151 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t150, 24);
			let t152 = t149 | t151;
			let t153 = n32(x30, 0);
			if any_n(&t153) { i1d47310ff8bf585e(l, lid0, t153, n64(x18, 0), n32(t145, 0), n64(t152, 0)); }
			let t154 = n32(x30, 1);
			if any_n(&t154) { i1d47310ff8bf585e(l, lid0.wrapping_add(8u32), t154, n64(x18, 1), n32(t145, 1), n64(t152, 1)); }
			let t155 = n32(x30, 2);
			if any_n(&t155) { i1d47310ff8bf585e(l, lid0.wrapping_add(16u32), t155, n64(x18, 2), n32(t145, 2), n64(t152, 2)); }
			let t156 = n32(x30, 3);
			if any_n(&t156) { i1d47310ff8bf585e(l, lid0.wrapping_add(24u32), t156, n64(x18, 3), n32(t145, 3), n64(t152, 3)); }
			let t157 = t130 * x33;
			let t158 = splat(2u32);
			let t159 = t157 + t158;
			let t160 = ix_on(x30, t70);
			let t161 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t160, 24);
			let t162: R<8> = lo(t161);
			let t163 = shl64(cat_w(t162, Z8), 32u64 as u32);
			let t164 = t163 | splat64(320u64);
			let t165 = n32(x30, 0);
			if any_n(&t165) { i1d47310ff8bf585e(l, lid0, t165, n64(x18, 0), n32(t159, 0), n64(t164, 0)); }
			let t166 = n32(x30, 1);
			if any_n(&t166) { i1d47310ff8bf585e(l, lid0.wrapping_add(8u32), t166, n64(x18, 1), n32(t159, 1), n64(t164, 1)); }
			let t167 = n32(x30, 2);
			if any_n(&t167) { i1d47310ff8bf585e(l, lid0.wrapping_add(16u32), t167, n64(x18, 2), n32(t159, 2), n64(t164, 2)); }
			let t168 = n32(x30, 3);
			if any_n(&t168) { i1d47310ff8bf585e(l, lid0.wrapping_add(24u32), t168, n64(x18, 3), n32(t159, 3), n64(t164, 3)); }
		}
		x20 = x20 + x31_4;
		x24 = x24.wrapping_add(x10);
	}
	ibee3cd598e607d4b(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t169 = iota(x9);
		let t170 = cne_r(t169, t0);
		let t171 = live & t170;
		{
			live = live & !t171;
		}
		if any(&live) {
			let t172 = ne64(x22, splat64(9223372036854775807u64));
			let t173 = x17 + splat64(336u64);
			let t174: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
			let t175 = ldj_u64(|j| (t174[j] as *const u8) as *const u8);
			let t176 = eq64(t175, splat64((9223372036854775808u64 as i64) as u64));
			let t177 = t172 & t176;
			let t178 = live & t177;
			{
				let t179: R<8> = lo(x22);
				let t180 = splat(x15_8);
				let t181 = i3030b5bb4997407d(l, lid0, t178, x16, t179, t180);
				let t182 = x17 + splat64(336u64);
				let t183: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
				sta_u64(t182, t178, t181);
			}
			if0688042dfb22207(l, lid0, live, x17, x20);
			let t184 = x17 + splat64(344u64);
			let t185: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t184, live, x23);
			let t186 = splat(3u32);
			let t187 = t186 * x20;
			let t188 = i37bd73fb32ab1aa1(l, lid0, live, x18, t187);
		}
	}
}

/// `scan_item`.
pub(super) unsafe fn id2323a5225c38fd8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, mut x3: R<8>) -> [[u8; 32]; 32] {
	let mut x11 = [[0u8; 56]; 32];
	let mut x4_26: u16 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [Z8; 15];
	let mut live = k;
	let mut res: [[u8; 32]; 32] = [[0u8; 32]; 32];
	if !any(&live) { return res; }
	x4_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x4_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1 = clt_r(x3, x2);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = x0 + splat64(24u64);
		let t4 = lda_u64(t3, t2);
		let t5 = i686cc659cedf39ca(l, lid0, t2, t4, x3);
		let t6 = iota(0u32);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		x4_0 = bsl_r(t2, t8, x4_0);
		let t9 = ix_on(t2, t6);
		let t10 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t9, 24);
		x4_4 = bsl_r(t2, t10, x4_4);
		let t11 = ix_on(t2, t6);
		let t12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t11, 24);
		x4_8 = bsl_r(t2, t12, x4_8);
		let t13 = ix_on(t2, t6);
		let t14 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t13, 24);
		x4_12 = bsl_r(t2, t14, x4_12);
		let t15 = ix_on(t2, t6);
		let t16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 24);
		x4_16 = bsl_r(t2, t16, x4_16);
		let t17 = ix_on(t2, t6);
		let t18 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t17, 24);
		x4_20 = bsl_r(t2, t18, x4_20);
		let mut t19 = [[0u8; 32]; 32];
		let t20 = words8(x4_0);
		let t21 = words8(x4_4);
		let t22 = words8(x4_8);
		let t23 = words8(x4_12);
		let t24 = words8(x4_16);
		let t25 = words8(x4_20);
		let t26 = words8(x4_24);
		let t27 = words8(x4_25);
		let t28 = words8(x4_28);
		for j in 0..32 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t26[j] != 0); (t19[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t27[j] != 0); (t19[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words8(t2);
		for j in 0..32 { if t29[j] != 0 { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = live & !t2;
	}
	if any(&live) {
		x3 = x3 - x2;
		let t30 = x1 + splat64(344u64);
		x5 = lda_u32(t30, live);
		let t31 = x1 + splat64(348u64);
		x6 = lda_u32(t31, live);
		let t32 = Z8;
		let t33 = ceq_r(x3, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = splat(488u32);
			let t36 = t35 + x5;
			let t37 = ia11d80a9c3b6acfe(l, lid0, t34, x1, t35, t36);
			let t38 = iota(0u32);
			let t39 = ix_on(t34, t38);
			let t40 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t39, 24);
			x4_0 = bsl_r(t34, t40, x4_0);
			let t41 = ix_on(t34, t38);
			let t42 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 24);
			x4_4 = bsl_r(t34, t42, x4_4);
			let t43 = ix_on(t34, t38);
			let t44 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(8) as *const u8, t43, 24);
			x4_8 = bsl_r(t34, t44, x4_8);
			let t45 = ix_on(t34, t38);
			let t46 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(12) as *const u8, t45, 24);
			x4_12 = bsl_r(t34, t46, x4_12);
			let t47 = ix_on(t34, t38);
			let t48 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(16) as *const u8, t47, 24);
			x4_16 = bsl_r(t34, t48, x4_16);
			let t49 = ix_on(t34, t38);
			let t50 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(20) as *const u8, t49, 24);
			x4_20 = bsl_r(t34, t50, x4_20);
			let t51 = splat(336u32);
			x4_28 = bsl_r(t34, t51, x4_28);
			let mut t52 = [[0u8; 32]; 32];
			let t53 = words8(x4_0);
			let t54 = words8(x4_4);
			let t55 = words8(x4_8);
			let t56 = words8(x4_12);
			let t57 = words8(x4_16);
			let t58 = words8(x4_20);
			let t59 = words8(x4_24);
			let t60 = words8(x4_25);
			let t61 = words8(x4_28);
			for j in 0..32 { (t52[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t53[j]); (t52[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t54[j]); (t52[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t55[j]); (t52[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t56[j]); (t52[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t57[j]); (t52[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t58[j]); (t52[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t59[j] != 0); (t52[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t60[j] != 0); (t52[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t52[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t61[j]); }
			let t62 = words8(t34);
			for j in 0..32 { if t62[j] != 0 { res[j] = (((t52.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = live & !t34;
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64 = ceq_r(x3, t63);
			let t65 = live & t64;
			if any(&t65) {
				let t66 = splat(488u32);
				let t67 = t66 + x5;
				let t68 = t66 + x5;
				let t69 = t68 + x6;
				let t70 = ia11d80a9c3b6acfe(l, lid0, t65, x1, t67, t69);
				let t71 = iota(0u32);
				let t72 = ix_on(t65, t71);
				let t73 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t72, 24);
				x4_0 = bsl_r(t65, t73, x4_0);
				let t74 = ix_on(t65, t71);
				let t75 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(4) as *const u8, t74, 24);
				x4_4 = bsl_r(t65, t75, x4_4);
				let t76 = ix_on(t65, t71);
				let t77 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(8) as *const u8, t76, 24);
				x4_8 = bsl_r(t65, t77, x4_8);
				let t78 = ix_on(t65, t71);
				let t79 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(12) as *const u8, t78, 24);
				x4_12 = bsl_r(t65, t79, x4_12);
				let t80 = ix_on(t65, t71);
				let t81 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(16) as *const u8, t80, 24);
				x4_16 = bsl_r(t65, t81, x4_16);
				let t82 = ix_on(t65, t71);
				let t83 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(20) as *const u8, t82, 24);
				x4_20 = bsl_r(t65, t83, x4_20);
				let t84 = splat(340u32);
				x4_28 = bsl_r(t65, t84, x4_28);
				let mut t85 = [[0u8; 32]; 32];
				let t86 = words8(x4_0);
				let t87 = words8(x4_4);
				let t88 = words8(x4_8);
				let t89 = words8(x4_12);
				let t90 = words8(x4_16);
				let t91 = words8(x4_20);
				let t92 = words8(x4_24);
				let t93 = words8(x4_25);
				let t94 = words8(x4_28);
				for j in 0..32 { (t85[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t86[j]); (t85[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t87[j]); (t85[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t88[j]); (t85[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t89[j]); (t85[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t90[j]); (t85[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t91[j]); (t85[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t92[j] != 0); (t85[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t93[j] != 0); (t85[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t85[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
				let t95 = words8(t65);
				for j in 0..32 { if t95[j] != 0 { res[j] = (((t85.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = live & !t65;
			}
			if any(&live) {
				let t96 = splat(2u32);
				let t97 = x3 - t96;
				x7 = R(core::array::from_fn(|r| vshlq_u32(t97[r], vdupq_n_s32(-1))));
				let t98 = i07e93547c08fa5dd(l, lid0, live, x0, x7);
				x8 = lo(t98);
				let t99 = x3 - t96;
				let t100: R<8> = R(core::array::from_fn(|r| vandq_u32(t99[r], vdupq_n_u32(1u32))));
				let t101 = splat(4u32);
				let t102 = t101 * t100;
				let t103 = x8 + t102;
				let t104: R<8> = lo(t103);
				let t105 = x1 + cat_w(t104, Z8);
				x9 = lda_u32(t105, live);
				let t106 = x3 - t96;
				let t107: R<8> = R(core::array::from_fn(|r| vandq_u32(t106[r], vdupq_n_u32(1u32))));
				x10 = ceq_r(t107, t63);
				let mut t108 = Z8;
				let t109 = live & x10;
				let t110 = live & !x10;
				{
					t108 = bsl_r(t109, t101, t108);
				}
				{
					t108 = bsl_r(t110, t32, t108);
				}
				x4_28 = x8 + t108;
				let mut t111 = Z8;
				let t112 = live & x10;
				let t113 = live & !x10;
				{
					let t114 = ceq_r(x9, t0);
					let t115: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r])));
					t111 = bsl_r(t112, t115, t111);
				}
				{
					let t116 = ceq_r(x9, t0);
					let t117 = splat(4294967294u32);
					let t118 = ceq_r(x9, t117);
					let t119 = t116 | t118;
					let t120: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t119[r])));
					t111 = bsl_r(t113, t120, t111);
				}
				x4_24 = tst_r(t111, t111);
				let t121 = !x4_24;
				let t122 = live & t121;
				if any(&t122) {
					let t123 = ia11d80a9c3b6acfe(l, lid0, t122, x1, t32, t32);
					let t124 = iota(0u32);
					let t125 = ix_on(t122, t124);
					let t126 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t125, 24);
					x4_0 = bsl_r(t122, t126, x4_0);
					let t127 = ix_on(t122, t124);
					let t128 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t127, 24);
					x4_4 = bsl_r(t122, t128, x4_4);
					let t129 = ix_on(t122, t124);
					let t130 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(8) as *const u8, t129, 24);
					x4_8 = bsl_r(t122, t130, x4_8);
					let t131 = ix_on(t122, t124);
					let t132 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(12) as *const u8, t131, 24);
					x4_12 = bsl_r(t122, t132, x4_12);
					let t133 = ix_on(t122, t124);
					let t134 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(16) as *const u8, t133, 24);
					x4_16 = bsl_r(t122, t134, x4_16);
					let t135 = ix_on(t122, t124);
					let t136 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(20) as *const u8, t135, 24);
					x4_20 = bsl_r(t122, t136, x4_20);
					let mut t137 = [[0u8; 32]; 32];
					let t138 = words8(x4_0);
					let t139 = words8(x4_4);
					let t140 = words8(x4_8);
					let t141 = words8(x4_12);
					let t142 = words8(x4_16);
					let t143 = words8(x4_20);
					let t144 = words8(x4_24);
					let t145 = words8(x4_25);
					let t146 = words8(x4_28);
					for j in 0..32 { (t137[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t138[j]); (t137[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t139[j]); (t137[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t140[j]); (t137[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t141[j]); (t137[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t142[j]); (t137[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t143[j]); (t137[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t144[j] != 0); (t137[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t145[j] != 0); (t137[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t137[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t146[j]); }
					let t147 = words8(t122);
					for j in 0..32 { if t147[j] != 0 { res[j] = (((t137.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !t122;
				}
				if any(&live) {
					let t148 = ida549bef03c7ce20(l, lid0, live, x0, x7);
					let t149 = words8(live);
					for j in 0..32 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t150 = Z8;
					let t151 = live & x10;
					let t152 = live & !x10;
					if any(&t151) {
						let t153 = iota(0u32);
						let t154 = ix_on(t151, t153);
						let t155 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t154, 56);
						t150 = bsl_r(t151, t155, t150);
					}
					if any(&t152) {
						let t156 = iota(0u32);
						let t157 = ix_on(t152, t156);
						let t158 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t157, 56);
						t150 = bsl_r(t152, t158, t150);
					}
					x4_24 = tst_r(t150, t150);
					let t159 = ceq_r(x9, t0);
					x4_25 = x10 | t159;
					let mut t160 = Z16;
					let t161 = live & x10;
					let t162 = live & !x10;
					{
						let t163 = iota(0u32);
						let t164: R<8> = R(core::array::from_fn(|r| vmulq_u32(t163[r], vdupq_n_u32(56))));
						let t165: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t163[r], vdupq_n_u32(56))));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t160 = bsl_w(t161, t168, t160);
					}
					{
						let t169 = iota(0u32);
						let t170: R<8> = R(core::array::from_fn(|r| vmulq_u32(t169[r], vdupq_n_u32(56))));
						let t171: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t169[r], vdupq_n_u32(56))));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64((x11.as_mut_ptr() as *const u8) as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						t160 = bsl_w(t162, t174, t160);
					}
					x4_0 = lda_u32(t160, live);
					let t175 = t160 + splat64(4u64);
					x4_4 = lda_u32(t175, live);
					let t176 = t160 + splat64(8u64);
					x4_8 = lda_u32(t176, live);
					let t177 = t160 + splat64(12u64);
					x4_12 = lda_u32(t177, live);
					let t178 = t160 + splat64(16u64);
					x4_16 = lda_u32(t178, live);
					let t179 = t160 + splat64(20u64);
					x4_20 = lda_u32(t179, live);
					let mut t180 = [[0u8; 32]; 32];
					let t181 = words8(x4_0);
					let t182 = words8(x4_4);
					let t183 = words8(x4_8);
					let t184 = words8(x4_12);
					let t185 = words8(x4_16);
					let t186 = words8(x4_20);
					let t187 = words8(x4_24);
					let t188 = words8(x4_25);
					let t189 = words8(x4_28);
					for j in 0..32 { (t180[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t181[j]); (t180[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t182[j]); (t180[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t183[j]); (t180[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t184[j]); (t180[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t185[j]); (t180[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t186[j]); (t180[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t187[j] != 0); (t180[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t188[j] != 0); (t180[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t180[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
					let t190 = words8(live);
					for j in 0..32 { if t190[j] != 0 { res[j] = (((t180.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `consolidate_ranks_items_inner`.
pub(super) unsafe fn id269c3d8b41499f6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i0cad3b0b1138c931(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn id26a7ef4e4c5e229(l: &Launch, lid0: u32, k: R<8>, mut x0: R<16>, x1: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn id26fd233f99b83e9(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i3e68c44dcc5da065(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `docs_module`.
pub(super) unsafe fn id27f7cc91fe2d4b8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat_n(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat_n(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo_n(t6);
	let t8 = x0 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	res = ldj_u64_n(|j| (t9[j] as *const u8) as *const u8);
	return res;
}

/// `r64`.
#[inline]
pub(super) unsafe fn id28abd1ba1f27ae7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat_n(63u32);
	let t1 = x0 + t0;
	let t2 = splat_n(!63u32);
	res = t1 & t2;
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn id299990b2b7877f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn id31eedd3bafe1735(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1b: *const u8, x1i: u32, x2: R<8>, x3: R<16>, x4: R<16>, x5: R<8>, x6: &mut R<8>) -> R<8> {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i5274e9d192eb4b2c(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(0u32);
			let t7 = words8(t6);
			stj_u64(live, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t7[j] as usize * 48));
			let t8 = cat_w(lo(x2), Z8);
			let t9 = words8(t6);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t9[j] as usize * 48));
			let t10 = words8(t6);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t10[j] as usize * 48));
			let t11 = splat64(((-1i32) as i64) as u64);
			let t12 = words8(t6);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t6);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words8(t6);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t14[j] as usize * 48));
			let t15: R<8> = R(core::array::from_fn(|r| vmulq_u32(t6[r], vdupq_n_u32(48))));
			let t16: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t6[r], vdupq_n_u32(48))));
			let t17 = cat_w(lo(t15), lo(t16));
			let t18 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t17;
			let t19 = cat_w(lo(t18), hi(t18));
			let t20 = n32(live, 0);
			if any_n(&t20) { iddf877c58dfc0a21(l, lid0, t20, x1b, x1i, 1u32, n64(t19, 0)); }
			let t21 = n32(live, 1);
			if any_n(&t21) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t21, x1b, x1i.wrapping_add(8u32), 1u32, n64(t19, 1)); }
			let t22 = n32(live, 2);
			if any_n(&t22) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t22, x1b, x1i.wrapping_add(16u32), 1u32, n64(t19, 2)); }
			let t23 = n32(live, 3);
			if any_n(&t23) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t23, x1b, x1i.wrapping_add(24u32), 1u32, n64(t19, 3)); }
			if !(0i32 != 0) { break; }
		}
		x10 = i9e05db1d00fabc20(l, lid0, live, &mut (*x0), x5, 30u32);
		let t24 = splat(4294967295u32);
		let t25 = ceq_r(x10, t24);
		let mut t26 = Z8;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t24, t26);
		}
		if any(&t28) {
			let t29 = ia26768c5565dfba8(l, lid0, t28, &mut (*x0), x1b, x1i, x2, x3, x10, &mut (*x6));
			t26 = bsl_r(t28, t29, t26);
		}
		res = bsl_r(live, t26, res);
		live = live & !live;
	}
	res
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn id34146d0a5cacfcb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iccb433f8e3c5766b(l, lid0, live, x0, x1);
	let t1 = splat_n(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn id354d50d6f8573a9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z8;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = iac1e5aade7120a4a(l, lid0, live, x9);
					}
					if t6 {
						i9d87fe6f1590986e(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i6f678c3d83f89a3e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z8;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z8;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<8>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i1ddf57e430045a42(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i1ddf57e430045a42(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i9d87fe6f1590986e(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `src_arity`.
pub(super) unsafe fn id3e580d9edf3d164(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `intern_hash_items_n`.
#[inline]
pub(super) unsafe fn id3f8289c6b3f1919(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	res = ib5a69d77eab126c2(l, lid0, live, t2);
	return res;
}

/// `k0_pass_scan_items_inner`.
pub(super) unsafe fn id450a9b99759f5a6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = n32(live, 0);
					let t12 = if any_n(&t11) { Some(i131cb315b1b13886(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i131cb315b1b13886(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i131cb315b1b13886(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i131cb315b1b13886(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
					t6 = t12.or(t14).or(t16).or(t18).unwrap();
				} else {
					t6 = 0u32;
				}
				let t19 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t19);
				let t20 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn id45a7779b0c74636(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [Z8; 9];
	let [mut x15, mut x16, mut x17] = [Z16; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i6faf95624718c2a6(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i5666b9a2c516bdc8(l, lid0, splat(u32::MAX), x16);
	x19 = i59e26fd0a64bf471(l, lid0, splat(u32::MAX), x15, x18);
	let t23 = i2e6e3deea1f06701(l, lid0, splat(u32::MAX), x18);
	let t24 = cgt_r(x19, t0);
	let mut t25 = Z8;
	let t26 = !t24;
	{
		t25 = bsl_r(t24, x19, t25);
	}
	{
		let t27 = splat(1u32);
		t25 = bsl_r(t26, t27, t25);
	}
	let t28 = splat(40u32);
	let t29 = t28 * t25;
	let t30 = t23 + t29;
	let t31 = cat_w(lo(t30), Z8);
	let t32 = ida023589e87e34fb(l, lid0, splat(u32::MAX), arg5, 2u32, t31);
	if !(t32) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		let t33 = splat(x21);
		let t34 = clt_r(t33, x13);
		if !any(&t34) { break; }
		let t35 = x15 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64);
		let t36: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		x20 = x20 + t37;
		let t38 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t39 = i593ba73f8ced2c7b(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = i89857f9d7f93f602(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		let t40 = splat(x24);
		let t41 = clt_r(t40, x23);
		if !any(&t41) { break; }
		x25 = x9.wrapping_add(x24);
		let t42 = iota(x25);
		let t43 = clt_r(t42, x23);
		let mut t44: R<8> = t43;
		if any(&t43) {
			let t45 = iota(0u32);
			let t46: R<8> = R(core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(168))));
			let t47: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(168))));
			let t48 = cat_w(lo(t46), lo(t47));
			let t49 = splat64((t39.as_ptr() as *const u8) as usize as u64) + t48;
			let t50 = cat_w(lo(t49), hi(t49));
			let t51 = n32(t43, 0);
			let t52 = if any_n(&t51) { i19d57182bb0b1155(l, lid0, t51, n64(t50, 0), n32(t42, 0)) } else { Z2 };
			let t53 = n32(t43, 1);
			let t54 = if any_n(&t53) { i19d57182bb0b1155(l, lid0.wrapping_add(8u32), t53, n64(t50, 1), n32(t42, 1)) } else { Z2 };
			let t55 = n32(t43, 2);
			let t56 = if any_n(&t55) { i19d57182bb0b1155(l, lid0.wrapping_add(16u32), t55, n64(t50, 2), n32(t42, 2)) } else { Z2 };
			let t57 = n32(t43, 3);
			let t58 = if any_n(&t57) { i19d57182bb0b1155(l, lid0.wrapping_add(24u32), t57, n64(t50, 3), n32(t42, 3)) } else { Z2 };
			let t59 = j32([t52, t54, t56, t58]);
			t44 = bsl_r(t43, t59, t44);
		}
		x26 = t44;
		let mut t60 = Z8;
		let t61 = !x26;
		{
			let t62 = splat(1u32);
			t60 = bsl_r(x26, t62, t60);
		}
		{
			t60 = bsl_r(t61, t0, t60);
		}
		let t63 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t60, x9, x10, arg8);
		let t64 = iota(0u32);
		x27_0 = ld_u32((t63.as_ptr() as *const u8) as *const u8, t64, 8);
		x27_4 = ld_u32((t63.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 8);
		{
			let t65 = i2e6e3deea1f06701(l, lid0, x26, x18);
			let t66 = i59e26fd0a64bf471(l, lid0, x26, x15, x18);
			let t67 = splat(32u32);
			let t68 = t67 * t66;
			let t69 = t65 + t68;
			let t70 = x20 + x27_0;
			let t71 = splat(2u32);
			let t72 = t71 * t70;
			let t73 = t72 + t0;
			let t74 = splat(4u32);
			let t75 = t74 * t73;
			let t76 = t69 + t75;
			let t77: R<8> = lo(t76);
			let t78 = x15 + cat_w(t77, Z8);
			sta_u32(t78, x26, x13);
			let t79 = i2e6e3deea1f06701(l, lid0, x26, x18);
			let t80 = i59e26fd0a64bf471(l, lid0, x26, x15, x18);
			let t81 = t67 * t80;
			let t82 = t79 + t81;
			let t83 = x20 + x27_0;
			let t84 = t71 * t83;
			let t85 = splat(1u32);
			let t86 = t84 + t85;
			let t87 = t74 * t86;
			let t88 = t82 + t87;
			let t89: R<8> = lo(t88);
			let t90 = x15 + cat_w(t89, Z8);
			sta_u32(t90, x26, t42);
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `cand_key`.
pub(super) unsafe fn id4b3d436643af27f(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: R<8>, x5: &mut R<16>) -> R<8> {
	let mut x6 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x4, t2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7: R<8>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words8(x4);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t13 = splat(t9[j]);
				let t14 = splat(u32::MAX);
				let t15 = n32(t14, 0);
				let t16 = if any_n(&t15) { i133367126ecd6967(l, lid0, t15, arg0, t12, n32(t13, 0)) } else { Z2 };
				let t17 = n32(t14, 1);
				let t18 = if any_n(&t17) { i133367126ecd6967(l, lid0.wrapping_add(8u32), t17, arg0, t12, n32(t13, 1)) } else { Z2 };
				let t19 = n32(t14, 2);
				let t20 = if any_n(&t19) { i133367126ecd6967(l, lid0.wrapping_add(16u32), t19, arg0, t12, n32(t13, 2)) } else { Z2 };
				let t21 = n32(t14, 3);
				let t22 = if any_n(&t21) { i133367126ecd6967(l, lid0.wrapping_add(24u32), t21, arg0, t12, n32(t13, 3)) } else { Z2 };
				let t23 = j32([t16, t18, t20, t22]);
				t10[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t7 = regs8(t10);
		} else {
			t7 = i110b124c469ace19(l, lid0, t5, arg0, x1b, x1i, x4);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t24 = splat(4294967295u32);
		t4 = bsl_r(t6, t24, t4);
	}
	x6 = t4;
	let t25 = splat(4294967295u32);
	let t26 = ceq_r(x6, t25);
	let mut t27 = Z8;
	let t28 = live & t26;
	let t29 = live & !t26;
	{
		let t30 = splat(0i32 as u32);
		t27 = bsl_r(t28, t30, t27);
	}
	if any(&t29) {
		let t31 = i62b8ccd0d1ca7b32(l, lid0, t29, arg0, x2, x3, x6, &mut (*x5));
		t27 = bsl_r(t29, t31, t27);
	}
	res = t27;
	return res;
}

/// `ix_ordered`.
pub(super) unsafe fn id524327782914069(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = i5933340d865e3407(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat_n(4u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo_n(t2);
	let t4 = x0 + cat_w_n(t3, Z2);
	let t5 = addrs_w_n(t4, live);
	let t6 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
	let t7 = Z2;
	res = cne_r(t6, t7);
	return res;
}

/// `layer_of`.
pub(super) unsafe fn id5833010f269c4c7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z8; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z16; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = i14dcb7a8e787edf1(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = if47e88e206054137(l, lid0, live, x3_0);
	x3_36 = i5c582d5f67deb08d(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = t15 & t16;
	let t18 = Z8;
	let t19 = cne_r(t17, t18);
	let mut t20 = Z8;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = id92fc9a4024f45f1(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 32];
	let t38 = words16(x3_0);
	let t39 = words16(x3_8);
	let t40 = words16(x3_16);
	let t41 = words16(x3_24);
	let t42 = words8(x3_32);
	let t43 = words8(x3_36);
	let t44 = words8(x3_40);
	let t45 = words8(x3_44);
	let t46 = words8(x3_48);
	let t47 = words16(x3_56);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[32 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn id5d0cf894de320fd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z2; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z4; 54];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(0u64);
	x4 = t0;
	let t1 = Z2;
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w_n(lo_n(x5), Z2);
	x22 = cat_w_n(lo_n(x6), Z2);
	let t2: R<2> = lo_n(x21);
	let t3 = splat_n(63u32);
	let t4 = t2 & t3;
	let t5: R<2> = lo_n(t4);
	x23 = shrv64_n(x22, t5);
	x24 = x23 + splat64_n(1u64);
	let t6 = i0cfeab65699c236e(l, lid0, live, x24);
	x25 = cat_w_n(lo_n(t6), Z2);
	x26 = splat64_n(63u64) - x25;
	x27 = 1u64;
	let t7: R<2> = lo_n(x26);
	let t8 = t7 & t3;
	let t9: R<2> = lo_n(t8);
	x28 = shlv64_n(splat64_n(x27), t9);
	x29 = x28 + splat64_n(18446744073709551615u64);
	let t10: R<2> = lo_n(x21);
	let t11 = t10 & t3;
	let t12: R<2> = lo_n(t11);
	x30 = shlv64_n(x29, t12);
	x31 = x22 - x30;
	x32 = x21 + x26;
	x33 = x32 + splat64_n(18446744073709551614u64);
	let t13: R<2> = lo_n(x33);
	let t14 = t13 & t3;
	let t15: R<2> = lo_n(t14);
	x34 = shrv64_n(x31, t15);
	x35 = shl64_n(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t16: R<2> = lo_n(x33);
	let t17 = t16 & t3;
	let t18: R<2> = lo_n(t17);
	x37 = shlv64_n(splat64_n(x27), t18);
	x38 = x37 + splat64_n(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64_n(x36, 3u64 as u32);
	x40 = x4 + x39;
	let t19 = x40 + splat64_n(8u64);
	let t20 = x0 + t19;
	let t21 = addrs_w_n(t20, live);
	x8 = ldj_u64_n(|j| (t21[j] as *const u8) as *const u8);
	let t22 = splat_n(1u32);
	let t23 = lo_n(x8) & t22;
	x41 = cat_w_n(lo_n(t23), Z2);
	let t24 = ne64_n(x41, splat64_n(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r])));
	let t25 = splat_n(0i32 as u32);
	let t26 = cne_r(x42, t25);
	let t27 = live & t26;
	if any_n(&t27) {
		x43 = x8 & splat64_n(18446744073709551614u64);
		x44 = x4 + x43;
		x45 = lo_n(x7);
		x46 = ic7d50dc09d957531(l, lid0, t27, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w_n(t27, x47, x9);
	}
	let t28 = live & !t26;
	if any_n(&t28) {
		let t29 = x0 + x4;
		let t30 = addrs_w_n(t29, t28);
		x48 = ldj_u32_n(|j| (t30[j] as *const u8) as *const u8);
		x10 = i5dccb7c04b478c01(l, lid0, t28, x0, x4, x5, x6);
		let t31 = splat_n(4u32);
		let t32 = ceq_r(x48, t31);
		x49 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
		let t33 = cne_r(x49, t25);
		let t34 = t28 & t33;
		if any_n(&t34) {
			let t35 = x0 + x10;
			let t36 = addrs_w_n(t35, t34);
			x12 = ldj_u32_n(|j| (t36[j] as *const u8) as *const u8);
			x13 = cat_w_n(lo_n(x12), Z2);
			let t37 = x4 + splat64_n(4u64);
			let t38 = x0 + t37;
			let t39 = addrs_w_n(t38, t34);
			x14 = ldj_u32_n(|j| (t39[j] as *const u8) as *const u8);
			let t40 = ceq_r(x14, t1);
			x50 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
			let t41 = cne_r(x50, t25);
			let t42 = t34 & t41;
			if any_n(&t42) {
				x51 = x13;
				x15 = bsl_w_n(t42, x51, x15);
			}
			let t43 = t34 & !t41;
			if any_n(&t43) {
				let t44 = splat_n(18446744071562067968u64 as u32);
				let t45 = ceq_r(x14, t44);
				x52 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r])));
				let t46 = cne_r(x52, t25);
				let t47 = t43 & t46;
				if any_n(&t47) {
					x53 = sx64_n(x12);
					x54 = x53;
					x16 = bsl_w_n(t47, x54, x16);
				}
				let t48 = t43 & !t46;
				if any_n(&t48) {
					x55 = sx64_n(x14);
					x56 = shl64_n(x55, 3u64 as u32);
					x17 = x4 + x56;
					let t49 = x0 + x17;
					let t50 = addrs_w_n(t49, t48);
					x57 = ldj_u32_n(|j| (t50[j] as *const u8) as *const u8);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat_n(x59);
					x19 = x60;
					let mut t51 = t48;
					let mut t52 = Z2;
					loop {
						let t53 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
						t51 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t51[r], t52[r]), t53[r])));
						if !any_n(&t51) { break; }
						let mut t54 = Z2;
						let t55 = clt_r(x18, x19);
						x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t55[r])));
						let t56 = cne_r(x61, t25);
						let t57 = t51 & t56;
						if any_n(&t57) {
							x62 = x19 - x18;
							x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
							x64 = x18 + x63;
							x65 = cat_w_n(lo_n(x64), Z2);
							x66 = shl64_n(x65, 3u64 as u32);
							x67 = x17 + x66;
							let t58 = x67 + splat64_n(8u64);
							let t59 = x0 + t58;
							let t60 = addrs_w_n(t59, t57);
							x68 = ldj_u32_n(|j| (t60[j] as *const u8) as *const u8);
							let t61 = cle_r(x68, x6);
							x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
							x70 = x64 + t22;
							let t62 = cne_r(x69, t25);
							let mut t63 = Z2;
							let t64 = t57 & t62;
							let t65 = t57 & !t62;
							{
								t63 = bsl_r(t64, x70, t63);
							}
							{
								t63 = bsl_r(t65, x18, t63);
							}
							x71 = t63;
							let t66 = cne_r(x69, t25);
							let mut t67 = Z2;
							let t68 = t57 & t66;
							let t69 = t57 & !t66;
							{
								t67 = bsl_r(t68, x19, t67);
							}
							{
								t67 = bsl_r(t69, x64, t67);
							}
							x72 = t67;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t57, x73, x18);
							x19 = bsl_r(t57, x74, x19);
							t54 = t54 | t57;
						}
						let t70 = t51 & !t56;
						if any_n(&t70) {
							x75 = x18;
							x20 = bsl_r(t70, x75, x20);
							t52 = t52 | t70;
						}
					}
					x76 = cat_w_n(lo_n(x20), Z2);
					x77 = shl64_n(x76, 3u64 as u32);
					x78 = x17 + x77;
					let t71 = x78 + splat64_n(4u64);
					let t72 = x0 + t71;
					let t73 = addrs_w_n(t72, t48);
					x79 = ldj_u32_n(|j| (t73[j] as *const u8) as *const u8);
					x80 = cat_w_n(lo_n(x79), Z2);
					x81 = shl64_n(x80, 32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = bsl_w_n(t48, x83, x16);
				}
				x84 = x16;
				x15 = bsl_w_n(t43, x84, x15);
			}
			x85 = x15;
			x11 = bsl_w_n(t34, x85, x11);
		}
		let t74 = t28 & !t33;
		if any_n(&t74) {
			let t75 = x0 + x10;
			let t76 = addrs_w_n(t75, t74);
			x86 = ldj_u64_n(|j| (t76[j] as *const u8) as *const u8);
			x87 = x86;
			x11 = bsl_w_n(t74, x87, x11);
		}
		x88 = x11;
		x9 = bsl_w_n(t28, x88, x9);
	}
	res = x9;
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn id5d22674599513e0(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>) -> R<8> {
	let mut x10 = Z8;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z16; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 48u32);
	x6 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = splat64(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any(&t12) {
			let t13: R<8> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<8> = lo(x10);
			let t18 = ge64(cat_w(t17, Z8), x3);
			let t19 = t16 & t18;
			let t20: R<8> = lo(x10);
			let t21 = lt64(cat_w(t20, Z8), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<8> = t22;
			if any(&t23) {
				let t25: R<8> = lo(x10);
				let t26 = cat_w(t25, Z8) - x3;
				let t27 = i4dcd13b3ae931a8e(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = t12 & t24;
			{
				res = bsl_r(t28, x10, res);
				live = live & !t28;
			}
		}
		let t29 = t1 & live;
		let t30 = x8 + splat64(1u64);
		x8 = t30 & x5;
		t1 = t1 & live;
	}
	res
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn id625b229c6ec5a59(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z8);
	res = i591a85ba11140680(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `rel_own_len`.
pub(super) unsafe fn id636453c870f835d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(40u32);
	let t1 = x1 + t0;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4: R<2> = lo_n(t3);
	let t5 = x0 + cat_w_n(t4, Z2);
	let t6 = addrs_w_n(t5, live);
	res = ldj_u32_n(|j| (t6[j] as *const u8) as *const u8);
	return res;
}

/// `text_it`.
pub(super) unsafe fn id64b4f62672ed1c0(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z8; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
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
	let mut t8 = [[0u8; 40]; 32];
	let t9 = words8(x1_0);
	let t10 = words8(x1_4);
	let t11 = words8(x1_8);
	let t12 = words8(x1_12);
	let t13 = words8(x1_16);
	let t14 = words8(x1_20);
	let t15 = words8(x1_24);
	for j in 0..32 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..32 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `src_arity`.
#[inline]
pub(super) unsafe fn id7121e03412e77d3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any_n(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn id73a67147f72874d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = if92cded19cb8c3f2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

