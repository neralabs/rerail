//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_freeze`.
pub(super) unsafe fn if12323391a6840a2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i7e9ddf756fd72bc6(l, lid0, live, x1);
	let t1 = i5f252080db498e0f(l, lid0, live, x0);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32((t1.as_ptr() as *const u8) as *const u8, t3, 184);
	let t5 = splat((a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32);
	i7a90c79964fffb49(l, lid0, live, x1, t0, t5, t4);
	let t6 = ib5943c7806a6750c(l, lid0, live, x1);
	let t7 = Z2;
	i7a90c79964fffb49(l, lid0, live, x1, t6, t7, t7);
	let t8 = i0cfbf23dbc87b2ca(l, lid0, live, x1);
	i7a90c79964fffb49(l, lid0, live, x1, t8, t7, t7);
}

/// `order_seal_items_n`.
pub(super) unsafe fn if1f8c23ed6c1407d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_120 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1038529298b061fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = Z2;
	let t8 = live & x6_120;
	let t9 = live & !x6_120;
	{
		let t10 = Z2;
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `atoms_of`.
pub(super) unsafe fn if27bf974fa23f35c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words4(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t5[8 + j] as u64) << 32 | t5[j] as u64); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `k0_nodes`.
pub(super) unsafe fn if3346008455946a2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(3u32);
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
	let t13 = t12 + splat64(328u64);
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn if3d59384c74ec282(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z2);
	res = i1a4f08b278c05ac4(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `sk_cell`.
pub(super) unsafe fn if539e22d375b85b3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = t1 + t3;
	let t5 = splat(1u32);
	res = t4 - t5;
	return res;
}

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn if65e7c8a10d4c0aa(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i6e44251cbbdd3383(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `merge_sort_items_n`.
pub(super) unsafe fn if67b76f8fe5706cc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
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
	res = i0e4a0d14d7354857(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `ukl_sg_shuffle_up`.
pub(super) unsafe fn if6a0d53e184e9146(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let t2 = splat(x1);
	let t3 = words2(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs2(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn if6e23b559b75a220(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 8];
	let mut x27 = [[0u8; 24]; 8];
	let mut x28 = [[0u8; 24]; 8];
	let mut x34 = [[0u8; 64]; 8];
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
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [Z2; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [Z4; 6];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x16, splat(u32::MAX));
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t26, t27);
	let t28 = addrs_w(x18, splat(u32::MAX));
	x19 = x15_0 as u32;
	x20 = t0;
	x21 = ibac6f3f262721009(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t29 = splat64(0u64);
	x23 = t29;
	x24 = 0u32;
	loop {
		let t30 = splat(x24);
		let t31 = clt_r(t30, x21);
		if !any(&t31) { break; }
		x25 = x9.wrapping_add(x24);
		let t32 = iota(x25);
		let t33 = clt_r(t32, x21);
		let mut t34: R<2> = t33;
		if any(&t33) {
			let t35: R<2>;
			let t36 = bits(&t33);
			if t36.count_ones() <= 2 {
				let t37 = words4(x16);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = splat64((((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8) as usize as u64);
					let t41 = splat(x25.wrapping_add(j as u32));
					let t42 = i3a9a1e2bf6fa96be(l, lid0, splat(u32::MAX), t40, t41);
					t38[j] = vgetq_lane_u32::<0>(t42[0]);
				}
				t35 = regs2(t38);
			} else {
				t35 = i3a9a1e2bf6fa96be(l, lid0, t33, x16, t32);
			}
			let t43 = splat(0i32 as u32);
			let t44: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t35[r]), vreinterpretq_s32_u32(t43[r]))));
			t34 = bsl_r(t33, t44, t34);
		}
		x29 = t34;
		x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x29) {
			let t45 = i2918abefd5352608(l, lid0, x29, arg0, x19, x16, t32, x15_12, x26.as_mut_ptr() as *const u8, 0u32);
			x30 = bsl_r(x29, t45, x30);
			let t46 = i2918abefd5352608(l, lid0, x29, arg0, x19, x16, t32, x15_16, x27.as_mut_ptr() as *const u8, 0u32);
			let t47 = t46 & x30;
			x30 = bsl_r(x29, t47, x30);
			let t48 = i2918abefd5352608(l, lid0, x29, arg0, x19, x16, t32, x15_20, x28.as_mut_ptr() as *const u8, 0u32);
			let t49 = t48 & x30;
			x30 = bsl_r(x29, t49, x30);
		}
		let mut t50 = Z2;
		let t51 = !x30;
		{
			let t52 = splat(1u32);
			t50 = bsl_r(x30, t52, t50);
		}
		{
			t50 = bsl_r(t51, t0, t50);
		}
		let t53 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t50, x9, x10, arg8);
		let t54 = iota(0u32);
		x31_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x31_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55 = !x30;
		let t56 = x29 & t55;
		let mut t57 = Z4;
		let t58 = !t56;
		{
			let t59 = cat_w(lo(t32), Z2);
			t57 = bsl_w(t56, t59, t57);
		}
		{
			let t60 = splat64(9223372036854775807u64);
			t57 = bsl_w(t58, t60, t57);
		}
		x32 = i0dea0a9cf780e39b(l, lid0, 1u32, t57, x9, x10, arg8);
		let t61 = lt64(x32, x22);
		let mut t62 = Z4;
		let t63 = !t61;
		{
			t62 = bsl_w(t61, x32, t62);
		}
		{
			t62 = bsl_w(t63, x22, t62);
		}
		x22 = t62;
		let mut t64 = Z4;
		let t65 = !x30;
		if any(&x30) {
			let t66 = ix_on(x30, t54);
			let t67 = ld_u64((x28.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t66, 24);
			let t68 = splat(8u32);
			let (mut t69xl, mut t69xh, mut t69yl, mut t69yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
			vst1q_u32(t69xl.as_mut_ptr().add(0), t67[0]); vst1q_u32(t69xh.as_mut_ptr().add(0), t67[2]); vst1q_u32(t69yl.as_mut_ptr().add(0), t68[0]); vst1q_u32(t69yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t69xl.as_mut_ptr().add(4), t67[1]); vst1q_u32(t69xh.as_mut_ptr().add(4), t67[3]); vst1q_u32(t69yl.as_mut_ptr().add(4), t68[1]); vst1q_u32(t69yh.as_mut_ptr().add(4), Z);
			for j in 0..8 { let q = (((t69xh[j] as u64) << 32 | t69xl[j] as u64) as u64).checked_div(((t69yh[j] as u64) << 32 | t69yl[j] as u64) as u64).unwrap_or(0) as u64; t69xl[j] = q as u32; t69xh[j] = (q >> 32) as u32; }
			let t70: R<2> = R([vld1q_u32(t69xl.as_ptr().add(0)), vld1q_u32(t69xl.as_ptr().add(4))]);
			let t71: R<2> = R([vld1q_u32(t69xh.as_ptr().add(0)), vld1q_u32(t69xh.as_ptr().add(4))]);
			let t72 = cat_w(t70, t71);
			t64 = bsl_w(x30, t72, t64);
		}
		{
			t64 = bsl_w(t65, t29, t64);
		}
		let t73 = i0dea0a9cf780e39b(l, lid0, 0u32, t64, x9, x10, arg8);
		x23 = x23 + t73;
		if any(&x30) {
			x33 = x20 + x31_0;
			let t74 = words2(x30);
			for j in 0..8 { if t74[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t75: R<4>;
			let t76 = bits(&x30);
			if t76.count_ones() <= 2 {
				let t77 = words4(x16);
				let mut t78 = [0u32; 16];
				let mut t79 = t76;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80 = splat64((((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8) as usize as u64);
					let t81 = splat(x25.wrapping_add(j as u32));
					let t82 = splat(x15_8);
					let t83 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t80, t81, t82);
					t78[j] = vgetq_lane_u32::<0>(t83[0]);
					t78[8 + j] = vgetq_lane_u32::<0>(t83[2]);
				}
				t75 = regs4(t78);
			} else {
				let t84 = splat(x15_8);
				t75 = i1c5ec8f209decd30(l, lid0, x30, x16, t32, t84);
			}
			let t85 = words2(t54);
			stj_u64(x30, t75, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t85[j] as usize * 64));
			let t86 = ix_on(x30, t54);
			let t87 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t86, 24);
			let t88 = cat_w(lo(t87), Z2);
			let t89 = words2(t54);
			stj_u64(x30, t88, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t89[j] as usize * 64));
			let t90 = ix_on(x30, t54);
			let t91 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t90, 24);
			let t92 = cat_w(lo(t91), Z2);
			let t93 = words2(t54);
			stj_u64(x30, t92, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t93[j] as usize * 64));
			let t94 = ix_on(x30, t54);
			let t95 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t94, 24);
			let t96 = cat_w(lo(t95), Z2);
			let t97 = words2(t54);
			stj_u64(x30, t96, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t97[j] as usize * 64));
			let t98 = ix_on(x30, t54);
			let t99 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t98, 24);
			let t100 = words2(t54);
			stj_u64(x30, t99, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t100[j] as usize * 64));
			let t101 = ix_on(x30, t54);
			let t102 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t101, 24);
			let t103 = words2(t54);
			stj_u64(x30, t102, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t103[j] as usize * 64));
			let t104 = ix_on(x30, t54);
			let t105 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t104, 24);
			let t106 = words2(t54);
			stj_u64(x30, t105, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t106[j] as usize * 64));
			let t107 = ix_on(x30, t54);
			let t108 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t107, 24);
			let t109 = words2(t54);
			stj_u64(x30, t108, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t109[j] as usize * 64));
			x35 = 0u32;
			loop {
				if !(x35 < 8u32) { break; }
				let t110 = ix_on(x30, t54);
				let t111 = ld_u64((x34.as_mut_ptr() as *const u8).wrapping_add((x35 as u64).wrapping_mul(8u64) as usize) as *const u8, t110, 64);
				let t112 = splat(8u32);
				let t113 = t112 * x33;
				let t114 = splat(x35);
				let t115 = t113 + t114;
				let t116 = t112 * t115;
				let t117 = splat(352u32);
				let t118 = t117 + t116;
				let t119: R<2> = lo(t118);
				let t120 = x17 + cat_w(t119, Z2);
				sta_u64(t120, x30, t111);
				let t121 = x35;
				x35 = x35.wrapping_add(1u32);
			}
			let t122 = splat(3u32);
			let t123 = t122 * x33;
			let t124 = ix_on(x30, t54);
			let t125 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t124, 24);
			let t126: R<2> = lo(t125);
			let t127 = shl64(cat_w(t126, Z2), 32u64 as u32);
			let t128 = ix_on(x30, t54);
			let t129 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t128, 24);
			let t130 = t127 | t129;
			let t131 = bits(&x30);
			if t131.count_ones() <= 2 {
				let t132 = words4(x18);
				let t133 = words2(t123);
				let t134 = words4(t130);
				let mut t135 = t131;
				while t135 != 0 {
					let j = t135.trailing_zeros() as usize;
					t135 &= t135 - 1;
					let t136 = splat64((((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8) as usize as u64);
					let t137 = splat(t133[j]);
					let t138 = splat64((((t134[8 + j] as u64) << 32 | t134[j] as u64) as i64) as u64);
					i616b75bd3178b45a(l, lid0, splat(u32::MAX), t136, t137, t138);
				}
			} else {
				i616b75bd3178b45a(l, lid0, x30, x18, t123, t130);
			}
			let t139 = t122 * x33;
			let t140 = splat(1u32);
			let t141 = t139 + t140;
			let t142 = ix_on(x30, t54);
			let t143 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t142, 24);
			let t144: R<2> = lo(t143);
			let t145 = shl64(cat_w(t144, Z2), 32u64 as u32);
			let t146 = ix_on(x30, t54);
			let t147 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t146, 24);
			let t148 = t145 | t147;
			let t149 = bits(&x30);
			if t149.count_ones() <= 2 {
				let t150 = words4(x18);
				let t151 = words2(t141);
				let t152 = words4(t148);
				let mut t153 = t149;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = splat64((((t150[8 + j] as u64) << 32 | t150[j] as u64) as usize as *const u8) as usize as u64);
					let t155 = splat(t151[j]);
					let t156 = splat64((((t152[8 + j] as u64) << 32 | t152[j] as u64) as i64) as u64);
					i616b75bd3178b45a(l, lid0, splat(u32::MAX), t154, t155, t156);
				}
			} else {
				i616b75bd3178b45a(l, lid0, x30, x18, t141, t148);
			}
			let t157 = t122 * x33;
			let t158 = splat(2u32);
			let t159 = t157 + t158;
			let t160 = ix_on(x30, t54);
			let t161 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t160, 24);
			let t162: R<2> = lo(t161);
			let t163 = shl64(cat_w(t162, Z2), 32u64 as u32);
			let t164 = t163 | splat64(320u64);
			let t165 = bits(&x30);
			if t165.count_ones() <= 2 {
				let t166 = words4(x18);
				let t167 = words2(t159);
				let t168 = words4(t164);
				let mut t169 = t165;
				while t169 != 0 {
					let j = t169.trailing_zeros() as usize;
					t169 &= t169 - 1;
					let t170 = splat64((((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8) as usize as u64);
					let t171 = splat(t167[j]);
					let t172 = splat64((((t168[8 + j] as u64) << 32 | t168[j] as u64) as i64) as u64);
					i616b75bd3178b45a(l, lid0, splat(u32::MAX), t170, t171, t172);
				}
			} else {
				i616b75bd3178b45a(l, lid0, x30, x18, t159, t164);
			}
		}
		x20 = x20 + x31_4;
		x24 = x24.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		return;
	} else {
		let t173 = iota(x9);
		let t174 = cne_r(t173, t0);
		let t175 = live & t174;
		{
			live = live & !t175;
		}
		if any(&live) {
			let t176 = ne64(x22, splat64(9223372036854775807u64));
			let t177 = x17 + splat64(336u64);
			let t178: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(336u64 as u64 as usize));
			let t179 = ldj_u64(|j| (t178[j] as *const u8) as *const u8);
			let t180 = eq64(t179, splat64((9223372036854775808u64 as i64) as u64));
			let t181 = t176 & t180;
			let t182 = live & t181;
			{
				let t183: R<2> = lo(x22);
				let t184: R<4>;
				let t185 = bits(&t182);
				if t185.count_ones() <= 2 {
					let t186 = words4(x16);
					let t187 = words2(t183);
					let mut t188 = [0u32; 16];
					let mut t189 = t185;
					while t189 != 0 {
						let j = t189.trailing_zeros() as usize;
						t189 &= t189 - 1;
						let t190 = splat64((((t186[8 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8) as usize as u64);
						let t191 = splat(t187[j]);
						let t192 = splat(x15_8);
						let t193 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t190, t191, t192);
						t188[j] = vgetq_lane_u32::<0>(t193[0]);
						t188[8 + j] = vgetq_lane_u32::<0>(t193[2]);
					}
					t184 = regs4(t188);
				} else {
					let t194 = splat(x15_8);
					t184 = i1c5ec8f209decd30(l, lid0, t182, x16, t183, t194);
				}
				let t195 = x17 + splat64(336u64);
				let t196: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(336u64 as u64 as usize));
				sta_u64(t195, t182, t184);
			}
			i3500d2cc56df605c(l, lid0, live, x17, x20);
			let t197 = x17 + splat64(344u64);
			let t198: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t197, live, x23);
			let t199 = splat(3u32);
			let t200 = t199 * x20;
			let t201 = i72d0159f770232ab(l, lid0, live, x18, t200);
		}
	}
}

/// `rel_own_len`.
pub(super) unsafe fn if7097fcf22841b78(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u32(t5, live);
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn if71d5b67cf53d272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cache_open_open_inner`.
pub(super) unsafe fn if7c684210ef0d5c8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let [mut x7, mut x9, mut x12] = [Z2; 3];
	let mut x10 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(8u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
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
	{
		live = live & !t8;
	}
	if any(&live) {
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t17 = addrs_w(x10, live);
		x11 = (arg2 as *const u64).read_unaligned();
		let t18 = x10 + splat64(336u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(336u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(0u64));
		let t22 = x10 + splat64(328u64);
		let t23: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(328u64 as u64 as usize));
		let t24 = ldj_u64(|j| (t23[j] as *const u8) as *const u8);
		let t25 = eq64(t24, splat64(x11));
		x12 = t21 & t25;
		let t26 = x10 + splat64(320u64);
		let t27: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(320u64 as u64 as usize));
		let t28 = splat64(64u64);
		sta_u64(t26, live, t28);
		let mut t29 = Z2;
		let t30 = live & x12;
		let t31 = live & !x12;
		{
			let t32 = splat(1u32);
			t29 = bsl_r(t30, t32, t29);
		}
		{
			t29 = bsl_r(t31, t0, t29);
		}
		let t33 = x10 + splat64(344u64);
		let t34: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(344u64 as u64 as usize));
		let t35 = cat_w(lo(t29), Z2);
		sta_u64(t33, live, t35);
		let t36 = !x12;
		let t37 = live & t36;
		{
			let t38 = x10 + splat64(352u64);
			let t39: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(352u64 as u64 as usize));
			let t40 = splat64(0u64);
			sta_u64(t38, t37, t40);
			let t41 = x10 + splat64(360u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(360u64 as u64 as usize));
			sta_u64(t41, t37, t40);
			let t43 = x10 + splat64(368u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(368u64 as u64 as usize));
			sta_u64(t43, t37, t40);
			let t45 = x10 + splat64(376u64);
			let t46: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(376u64 as u64 as usize));
			sta_u64(t45, t37, t40);
			let t47 = x10 + splat64(328u64);
			let t48: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(328u64 as u64 as usize));
			sta_u64(t47, t37, t40);
		}
		let t49 = x10 + splat64(336u64);
		let t50: [usize; 8] = core::array::from_fn(|j| t17[j].wrapping_add(336u64 as u64 as usize));
		let t51 = splat64(1u64);
		sta_u64(t49, live, t51);
	}
}

/// `k0_term`.
pub(super) unsafe fn if80d0b6d3efa052f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x6 = [[0u8; 24]; 8];
	let mut x7 = [[0u8; 24]; 8];
	let mut x8 = [[0u8; 24]; 8];
	let mut x9 = [[0u8; 16]; 8];
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = ib6564e4a9565916e(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		loop {
			let t9 = words2(t8);
			for j in 0..8 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t10, 200);
			let t12 = iota(0u32);
			let t13 = words2(t12);
			stj_u64(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w(lo(x2), Z2);
			let t15 = words2(t12);
			stj_u64(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16: R<4>;
			let t17 = bits(&t8);
			if t17.count_ones() <= 2 {
				let t18 = words2(x2);
				let mut t19 = [0u32; 16];
				let mut t20 = t17;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
					let t22 = splat(t18[j]);
					let t23 = i2a9cac71882e0356(l, lid0, splat(u32::MAX), t21, t22);
					t19[j] = vgetq_lane_u32::<0>(t23[0]);
					t19[8 + j] = vgetq_lane_u32::<0>(t23[2]);
				}
				t16 = regs4(t19);
			} else {
				let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t26 = cat_w(lo(t24), lo(t25));
				let t27 = splat64(x0b as usize as u64) + t26;
				let t28 = cat_w(lo(t27), hi(t27));
				t16 = i2a9cac71882e0356(l, lid0, t8, t28, x2);
			}
			let t29 = words2(t12);
			stj_u64(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t29[j] as usize * 24));
			let t30 = bits(&t8);
			if t30.count_ones() <= 2 {
				let mut t31 = t30;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t33 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
					let t34 = splat64(t32 as usize as u64);
					i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t33, 3u32, t34);
				}
			} else {
				let t35 = iota(x1i);
				let t36: R<2> = R(core::array::from_fn(|r| vmulq_u32(t35[r], vdupq_n_u32(136))));
				let t37: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t35[r], vdupq_n_u32(136))));
				let t38 = cat_w(lo(t36), lo(t37));
				let t39 = splat64(x1b as usize as u64) + t38;
				let t40 = cat_w(lo(t39), hi(t39));
				let t41: R<2> = R(core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24))));
				let t42: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24))));
				let t43 = cat_w(lo(t41), lo(t42));
				let t44 = splat64((x6.as_mut_ptr() as *const u8) as usize as u64) + t43;
				let t45 = cat_w(lo(t44), hi(t44));
				i6876e7e4e970b30c(l, lid0, t8, t40, 3u32, t45);
			}
			if !(0i32 != 0) { break; }
		}
	}
	let t46 = live & !t7;
	if any(&t46) {
		let t47 = splat(46u32);
		let t48 = ceq_r(x4, t47);
		let t49 = t46 & t48;
		if any(&t49) {
			let t50: R<2>;
			let t51 = bits(&t49);
			if t51.count_ones() <= 2 {
				let t52 = words2(x2);
				let mut t53 = [0u32; 8];
				let mut t54 = t51;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
					let t56 = splat(t52[j]);
					let t57 = i20fe465c40948e92(l, lid0, splat(u32::MAX), t55, t56);
					t53[j] = vgetq_lane_u32::<0>(t57[0]);
				}
				t50 = regs2(t53);
			} else {
				let t58: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t59: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t60 = cat_w(lo(t58), lo(t59));
				let t61 = splat64(x0b as usize as u64) + t60;
				let t62 = cat_w(lo(t61), hi(t61));
				t50 = i20fe465c40948e92(l, lid0, t49, t62, x2);
			}
			let t63 = Z2;
			let t64 = ceq_r(t50, t63);
			let t65 = t49 & t64;
			if any(&t65) {
				let mut t66 = t65;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t66, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t66, t63, res);
					live = live & !t66;
					t66 = t66 & live;
					if any(&t66) {
						let t67 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t66 = t66 & t67;
					}
					if !any(&t66) { break; }
				}
			}
			let t68 = t49 & live;
			if any(&t68) {
				loop {
					let t69 = words2(t68);
					for j in 0..8 { if t69[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t70 = ix_on(t68, t0);
					let t71 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t70, 200);
					let t72 = iota(0u32);
					let t73 = words2(t72);
					stj_u64(t68, t71, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t73[j] as usize * 24));
					let t74 = cat_w(lo(x2), Z2);
					let t75 = words2(t72);
					stj_u64(t68, t74, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t75[j] as usize * 24));
					let t76: R<2>;
					let t77 = bits(&t68);
					if t77.count_ones() <= 2 {
						let t78 = words2(x2);
						let mut t79 = [0u32; 8];
						let mut t80 = t77;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
							let t82 = splat(t78[j]);
							let t83 = i20fe465c40948e92(l, lid0, splat(u32::MAX), t81, t82);
							t79[j] = vgetq_lane_u32::<0>(t83[0]);
						}
						t76 = regs2(t79);
					} else {
						let t84: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t85: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t86 = cat_w(lo(t84), lo(t85));
						let t87 = splat64(x0b as usize as u64) + t86;
						let t88 = cat_w(lo(t87), hi(t87));
						t76 = i20fe465c40948e92(l, lid0, t68, t88, x2);
					}
					let t89 = cat_w(lo(t76), Z2);
					let t90 = words2(t72);
					stj_u64(t68, t89, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t90[j] as usize * 24));
					let t91 = bits(&t68);
					if t91.count_ones() <= 2 {
						let mut t92 = t91;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93: *const u8 = ((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t94 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
							let t95 = splat64(t93 as usize as u64);
							i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t94, 4u32, t95);
						}
					} else {
						let t96 = iota(x1i);
						let t97: R<2> = R(core::array::from_fn(|r| vmulq_u32(t96[r], vdupq_n_u32(136))));
						let t98: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t96[r], vdupq_n_u32(136))));
						let t99 = cat_w(lo(t97), lo(t98));
						let t100 = splat64(x1b as usize as u64) + t99;
						let t101 = cat_w(lo(t100), hi(t100));
						let t102: R<2> = R(core::array::from_fn(|r| vmulq_u32(t72[r], vdupq_n_u32(24))));
						let t103: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t72[r], vdupq_n_u32(24))));
						let t104 = cat_w(lo(t102), lo(t103));
						let t105 = splat64((x7.as_mut_ptr() as *const u8) as usize as u64) + t104;
						let t106 = cat_w(lo(t105), hi(t105));
						i6876e7e4e970b30c(l, lid0, t68, t101, 4u32, t106);
					}
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t107 = t46 & !t48;
		if any(&t107) {
			let t108 = splat(44u32);
			let t109 = ceq_r(x4, t108);
			let t110 = t107 & t109;
			if any(&t110) {
				let t111 = i98d926fe5678a5ce(l, lid0, t110, x0b, x0i, x2, &mut x5);
				let t112 = !t111;
				let t113 = t110 & t112;
				if any(&t113) {
					let mut t114 = t113;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t114, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t115 = splat(1u32);
						res = bsl_r(t114, t115, res);
						live = live & !t114;
						t114 = t114 & live;
						if any(&t114) {
							let t116 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t114 = t114 & t116;
						}
						if !any(&t114) { break; }
					}
				}
				let t117 = t110 & live;
				if any(&t117) {
					loop {
						let t118 = words2(t117);
						for j in 0..8 { if t118[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t119 = ix_on(t117, t0);
						let t120 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t119, 200);
						let t121 = iota(0u32);
						let t122 = words2(t121);
						stj_u64(t117, t120, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t122[j] as usize * 24));
						let t123 = cat_w(lo(x2), Z2);
						let t124 = words2(t121);
						stj_u64(t117, t123, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t124[j] as usize * 24));
						let t125 = words2(t121);
						stj_u64(t117, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t125[j] as usize * 24));
						let t126 = bits(&t117);
						if t126.count_ones() <= 2 {
							let mut t127 = t126;
							while t127 != 0 {
								let j = t127.trailing_zeros() as usize;
								t127 &= t127 - 1;
								let t128: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t129 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
								let t130 = splat64(t128 as usize as u64);
								i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t129, 5u32, t130);
							}
						} else {
							let t131 = iota(x1i);
							let t132: R<2> = R(core::array::from_fn(|r| vmulq_u32(t131[r], vdupq_n_u32(136))));
							let t133: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t131[r], vdupq_n_u32(136))));
							let t134 = cat_w(lo(t132), lo(t133));
							let t135 = splat64(x1b as usize as u64) + t134;
							let t136 = cat_w(lo(t135), hi(t135));
							let t137: R<2> = R(core::array::from_fn(|r| vmulq_u32(t121[r], vdupq_n_u32(24))));
							let t138: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t121[r], vdupq_n_u32(24))));
							let t139 = cat_w(lo(t137), lo(t138));
							let t140 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t139;
							let t141 = cat_w(lo(t140), hi(t140));
							i6876e7e4e970b30c(l, lid0, t117, t136, 5u32, t141);
						}
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t142 = t107 & !t109;
			if any(&t142) {
				let t143 = splat(43u32);
				let t144 = ceq_r(x4, t143);
				let t145 = t142 & t144;
				if any(&t145) {
					loop {
						let t146 = words2(t145);
						for j in 0..8 { if t146[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t147 = ix_on(t145, t0);
						let t148 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t147, 200);
						let t149 = iota(0u32);
						let t150 = words2(t149);
						stj_u64(t145, t148, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t150[j] as usize * 16));
						let t151 = cat_w(lo(x2), Z2);
						let t152 = words2(t149);
						stj_u64(t145, t151, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t152[j] as usize * 16));
						let t153 = bits(&t145);
						if t153.count_ones() <= 2 {
							let mut t154 = t153;
							while t154 != 0 {
								let j = t154.trailing_zeros() as usize;
								t154 &= t154 - 1;
								let t155: *const u8 = ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
								let t156 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
								let t157 = splat64(t155 as usize as u64);
								i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t156, 6u32, t157);
							}
						} else {
							let t158 = iota(x1i);
							let t159: R<2> = R(core::array::from_fn(|r| vmulq_u32(t158[r], vdupq_n_u32(136))));
							let t160: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t158[r], vdupq_n_u32(136))));
							let t161 = cat_w(lo(t159), lo(t160));
							let t162 = splat64(x1b as usize as u64) + t161;
							let t163 = cat_w(lo(t162), hi(t162));
							let t164: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t149[r])));
							let t165: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t149[r])));
							let t166 = cat_w(t164, t165);
							let t167 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t166;
							let t168 = cat_w(lo(t167), hi(t167));
							i6876e7e4e970b30c(l, lid0, t145, t163, 6u32, t168);
						}
						if !(0i32 != 0) { break; }
					}
				}
				let t169 = t142 & !t144;
				if any(&t169) {
					let mut t170 = t169;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t170, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t171 = splat(2u32);
						res = bsl_r(t170, t171, res);
						live = live & !t170;
						t170 = t170 & live;
						if any(&t170) {
							let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t170 = t170 & t172;
						}
						if !any(&t170) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t173 = splat(4294967295u32);
		res = bsl_r(live, t173, res);
		live = live & !live;
	}
	res
}

/// `doc_of`.
pub(super) unsafe fn if8296ff75c7aad60(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 8] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia3e80698c8502d14(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia3e80698c8502d14(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = ia3e80698c8502d14(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = ia3e80698c8502d14(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = i4c8fadfa41542ed9(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn if9361c2061f3f1df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i664deaf38b72b8fe(l, lid0, live, x0);
	x3 = idaceecb81b4f4f0d(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t4 = i3f58c4cdc71b408e(l, lid0, live, x0, x1, x6);
		let t5 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t7: R<2> = lo(x1);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = i92b8cb5a55573a52(l, lid0, live, t9, x4, &mut x5);
	let t11 = splat(1u32);
	let t12 = x2 - t11;
	x7 = t10 & t12;
	let mut t13 = live;
	loop {
		let t14 = bits(&t13);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = words4(x0);
				let mut x0_j: *const u8 = ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8;
				let t17 = words2(x2);
				let mut x2_j: u32 = t17[j];
				let t18 = words2(x3);
				let mut x3_j: u32 = t18[j];
				let t19 = words2(x7);
				let mut x7_j: u32 = t19[j];
				loop {
					if !((x0_j.wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2_j.wrapping_sub(1u32);
				}
				let mut t20 = words2(x7);
				t20[j] = x7_j as u32;
				x7 = regs2(t20);
			}
			break;
		}
		let t21 = t0 * x7;
		let t22 = x3 + t21;
		let t23: R<2> = lo(t22);
		let t24 = x0 + cat_w(t23, Z2);
		let t25 = lda_u32(t24, t13);
		let t26 = Z2;
		let t27 = cne_r(t25, t26);
		t13 = t13 & t27;
		if !any(&t13) { break; }
		let t28 = x7 + t11;
		let t29 = x2 - t11;
		let t30 = t28 & t29;
		x7 = bsl_r(t13, t30, x7);
	}
	let t31 = t0 * x7;
	let t32 = x3 + t31;
	let t33: R<2> = lo(t32);
	let t34 = x0 + cat_w(t33, Z2);
	sta_u32(t34, live, x1);
	let t35 = x0 + splat64(368u64);
	let t36 = lda_u64(t35, live);
	let t37 = t36 + splat64(1u64);
	let t38 = x0 + splat64(368u64);
	sta_u64(t38, live, t37);
}

/// `text_next`.
pub(super) unsafe fn if9385eee74987c82(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = x0 + splat64(12u64);
	let t3 = lda_u32(t2, live);
	let t4 = cge_r(t1, t3);
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12 = t9 + t11;
		sta_u32(x1, live, t12);
		let t13: R<2> = lo(t10);
		let t14 = t8 + cat_w(t13, Z2);
		x3 = lda_u8(t14, live);
		let t15 = x0 + splat64(16u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(16u64 as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t17[r])));
		let t19 = splat(92u32);
		let t20 = cne_r(x3, t19);
		let t21 = t18 | t20;
		let t22 = live & t21;
		if any(&t22) {
			let t23 = splat(128u32);
			let t24 = clt_r(x3, t23);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, t11, t25);
			}
			{
				let t28 = splat(224u32);
				let t29 = clt_r(x3, t28);
				let mut t30 = Z2;
				let t31 = t27 & t29;
				let t32 = t27 & !t29;
				{
					let t33 = splat(2u32);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					let t34 = splat(240u32);
					let t35 = clt_r(x3, t34);
					let mut t36 = Z2;
					let t37 = t32 & t35;
					let t38 = t32 & !t35;
					{
						let t39 = splat(3u32);
						t36 = bsl_r(t37, t39, t36);
					}
					{
						let t40 = splat(4u32);
						t36 = bsl_r(t38, t40, t36);
					}
					t30 = bsl_r(t32, t36, t30);
				}
				t25 = bsl_r(t27, t30, t25);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				let t42 = splat(x5);
				let t43 = clt_r(t42, x4);
				let t44 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t45 = x0 + splat64(12u64);
				let t46: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = clt_r(t44, t47);
				let t49 = t43 & t48;
				t41 = t41 & t49;
				if !any(&t41) { break; }
				let t50 = lda_u32(x2, t41);
				let t51 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t52 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t53 = t52;
				let t54 = t52 + t11;
				sta_u32(x1, t41, t54);
				let t55: R<2> = lo(t53);
				let t56 = t51 + cat_w(t55, Z2);
				let t57 = lda_u8(t56, t41);
				let t58: R<2> = R(core::array::from_fn(|r| vshlq_u32(t57[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t59 = t50 | t58;
				sta_u32(x2, t41, t59);
				let t60 = t41 & live;
				let t61 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t22, x4, res);
			live = live & !t22;
		}
		if any(&live) {
			let t62 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t63 = x0 + splat64(12u64);
			let t64: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = cge_r(t62, t65);
			let t67 = live & t66;
			if any(&t67) {
				let t68: R<2>;
				let t69 = bits(&t67);
				if t69.count_ones() <= 2 {
					let t70 = words4(x2);
					let mut t71 = [0u32; 8];
					let mut t72 = t69;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t19, ((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8);
						t71[j] = vgetq_lane_u32::<0>(t73[0]);
					}
					t68 = regs2(t71);
				} else {
					t68 = ib02b39ae344eb726(l, lid0, t67, t19, x2);
				}
				res = bsl_r(t67, t68, res);
				live = live & !t67;
			}
			if any(&live) {
				let t74 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t75 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t76 = t75;
				let t77 = t75 + t11;
				sta_u32(x1, live, t77);
				let t78: R<2> = lo(t76);
				let t79 = t74 + cat_w(t78, Z2);
				x6 = lda_u8(t79, live);
				let t80 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t81: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t80[r])));
				let t82: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t81[r])));
				let t83: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t82[r])));
				let t84: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t83[r])));
				let t85: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t84[r])));
				let t86: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t85[r])));
				let t87 = t86;
				't88: {
					let t89: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], Z))));
					if any(&t89) {
						let t90: R<2>;
						let t91 = bits(&t89);
						if t91.count_ones() <= 2 {
							let t92 = words4(x2);
							let mut t93 = [0u32; 8];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = splat(34u32);
								let t96 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t95, ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8);
								t93[j] = vgetq_lane_u32::<0>(t96[0]);
							}
							t90 = regs2(t93);
						} else {
							let t97 = splat(34u32);
							t90 = ib02b39ae344eb726(l, lid0, t89, t97, x2);
						}
						res = bsl_r(t89, t90, res);
						live = live & !t89;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(1)))));
					if any(&t98) {
						let t99: R<2>;
						let t100 = bits(&t98);
						if t100.count_ones() <= 2 {
							let t101 = words4(x2);
							let mut t102 = [0u32; 8];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t19, ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t99 = regs2(t102);
						} else {
							t99 = ib02b39ae344eb726(l, lid0, t98, t19, x2);
						}
						res = bsl_r(t98, t99, res);
						live = live & !t98;
					}
					let t105: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(2)))));
					if any(&t105) {
						let t106: R<2>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = words4(x2);
							let mut t109 = [0u32; 8];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = splat(10u32);
								let t112 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t111, ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8);
								t109[j] = vgetq_lane_u32::<0>(t112[0]);
							}
							t106 = regs2(t109);
						} else {
							let t113 = splat(10u32);
							t106 = ib02b39ae344eb726(l, lid0, t105, t113, x2);
						}
						res = bsl_r(t105, t106, res);
						live = live & !t105;
					}
					let t114: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(3)))));
					if any(&t114) {
						let t115: R<2>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let t117 = words4(x2);
							let mut t118 = [0u32; 8];
							let mut t119 = t116;
							while t119 != 0 {
								let j = t119.trailing_zeros() as usize;
								t119 &= t119 - 1;
								let t120 = splat(9u32);
								let t121 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t120, ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8);
								t118[j] = vgetq_lane_u32::<0>(t121[0]);
							}
							t115 = regs2(t118);
						} else {
							let t122 = splat(9u32);
							t115 = ib02b39ae344eb726(l, lid0, t114, t122, x2);
						}
						res = bsl_r(t114, t115, res);
						live = live & !t114;
					}
					let t123: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(4)))));
					if any(&t123) {
						let t124: R<2>;
						let t125 = bits(&t123);
						if t125.count_ones() <= 2 {
							let t126 = words4(x2);
							let mut t127 = [0u32; 8];
							let mut t128 = t125;
							while t128 != 0 {
								let j = t128.trailing_zeros() as usize;
								t128 &= t128 - 1;
								let t129 = splat(13u32);
								let t130 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t129, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8);
								t127[j] = vgetq_lane_u32::<0>(t130[0]);
							}
							t124 = regs2(t127);
						} else {
							let t131 = splat(13u32);
							t124 = ib02b39ae344eb726(l, lid0, t123, t131, x2);
						}
						res = bsl_r(t123, t124, res);
						live = live & !t123;
					}
					let t132: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(5)))));
					if any(&t132) {
						let t133: R<2>;
						let t134 = bits(&t132);
						if t134.count_ones() <= 2 {
							let t135 = words4(x0);
							let t136 = words4(x1);
							let mut t137 = [0u32; 8];
							let mut t138 = t134;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = i26da74c4d2143b61(l, lid0, splat(u32::MAX), ((t135[8 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8, ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8);
								t137[j] = vgetq_lane_u32::<0>(t139[0]);
							}
							t133 = regs2(t137);
						} else {
							t133 = i4b2d999c3b5c68df(l, lid0, t132, x0, x1);
						}
						x7 = bsl_r(t132, t133, x7);
						let t140 = splat(4294967295u32);
						let t141 = ceq_r(x7, t140);
						let mut t142 = Z2;
						let t143 = t132 & t141;
						let t144 = t132 & !t141;
						{
							t142 = bsl_r(t143, t140, t142);
						}
						if any(&t144) {
							let t145: R<2>;
							let t146 = bits(&t144);
							if t146.count_ones() <= 2 {
								let t147 = words2(x7);
								let t148 = words4(x2);
								let mut t149 = [0u32; 8];
								let mut t150 = t146;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = splat(t147[j]);
									let t152 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t151, ((t148[8 + j] as u64) << 32 | t148[j] as u64) as usize as *const u8);
									t149[j] = vgetq_lane_u32::<0>(t152[0]);
								}
								t145 = regs2(t149);
							} else {
								t145 = ib02b39ae344eb726(l, lid0, t144, x7, x2);
							}
							t142 = bsl_r(t144, t145, t142);
						}
						res = bsl_r(t132, t142, res);
						live = live & !t132;
					}
					let t153: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(6)))));
					if any(&t153) {
						let t154 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t155 = t154;
						let t156 = t154 - t11;
						sta_u32(x1, t153, t156);
						let t157: R<2>;
						let t158 = bits(&t153);
						if t158.count_ones() <= 2 {
							let t159 = words4(x2);
							let mut t160 = [0u32; 8];
							let mut t161 = t158;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t19, ((t159[8 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8);
								t160[j] = vgetq_lane_u32::<0>(t162[0]);
							}
							t157 = regs2(t160);
						} else {
							t157 = ib02b39ae344eb726(l, lid0, t153, t19, x2);
						}
						res = bsl_r(t153, t157, res);
						live = live & !t153;
					}
				}
			}
		}
	}
	res
}

/// `ix_rank`.
pub(super) unsafe fn if95245555cc42bd1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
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
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13: R<2>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = words2(x6);
				let t16 = words2(x2);
				let mut t17 = [0u32; 8];
				let mut t18 = t14;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = splat(t15[j]);
					let t20 = splat(t16[j]);
					let t21 = i87952a2fbb15fc6b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)), t19, t20);
					t17[j] = vgetq_lane_u32::<0>(t21[0]);
				}
				t13 = regs2(t17);
			} else {
				t13 = i3d1ca75bca57540d(l, lid0, t11, x0b, x0i, x6, x2);
			}
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t22 = Z2;
		let t23 = t8 & t12;
		let t24 = t8 & !t12;
		{
			let t25 = splat(1u32);
			t22 = bsl_r(t23, t25, t22);
		}
		{
			let t26 = Z2;
			t22 = bsl_r(t24, t26, t22);
		}
		let t27 = x5 + t22;
		x5 = bsl_r(t8, t27, x5);
		let t28 = t8 & live;
		let t29 = splat(1u32);
		let t30 = x6 + t29;
		let t31 = x6;
		x6 = t30;
	}
	res = x5;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn if989de476be4953d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = x0 + splat64(48u64);
		let t9 = lda_u32(t8, t6);
		let t10 = icaf2e28603a1602e(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn ifaa9d6b062b804aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [[0u8; 4160]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z2; 8];
	let [mut x16, mut x17] = [Z4; 2];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x16, splat(u32::MAX));
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x19 = i55ac571237d759bc(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8, 0u32);
	x20 = i38bc0e7bb907f6f2(l, lid0, splat(u32::MAX), x16);
	x21 = t0;
	x22 = x9;
	let mut t26 = live;
	loop {
		let t27 = iota(x22);
		let t28 = clt_r(t27, x20);
		t26 = t26 & t28;
		if !any(&t26) { break; }
		let t29: R<4>;
		let t30 = bits(&t26);
		if t30.count_ones() <= 2 {
			let t31 = words4(x16);
			let mut t32 = [0u32; 16];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = splat64((((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8) as usize as u64);
				let t35 = splat(x22.wrapping_add(j as u32));
				let t36 = i5746d1522e15dae0(l, lid0, splat(u32::MAX), t34, t35);
				t32[j] = vgetq_lane_u32::<0>(t36[0]);
				t32[8 + j] = vgetq_lane_u32::<0>(t36[2]);
			}
			t29 = regs4(t32);
		} else {
			t29 = i5746d1522e15dae0(l, lid0, t26, x16, t27);
		}
		let t37 = splat64(0u64);
		let t38 = ie9a40efacb8c668a(l, lid0, t26, x18.as_mut_ptr() as *const u8, 0u32, x19, t29, t37, t0, 0i32);
		let t39 = x21 + t38;
		x21 = bsl_r(t26, t39, x21);
		let t40 = t26 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t41);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t42 = iota(x9);
		let t43 = ceq_r(t42, t0);
		let t44 = live & t43;
		{
			let t45 = ifdd8b38b53c3bef1(l, lid0, t44, x17, x21);
			let t46 = bits(&t44);
			if t46 != 0 {
			    let j = 31 - t46.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t45)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t0;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		let t47 = splat(x25);
		let t48 = clt_r(t47, x20);
		if !any(&t48) { break; }
		x26 = x9.wrapping_add(x25);
		let t49 = iota(x26);
		let t50 = clt_r(t49, x20);
		let mut t51 = Z2;
		let t52 = !t50;
		if any(&t50) {
			let t53: R<4>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = words4(x16);
				let mut t56 = [0u32; 16];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = splat64((((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8) as usize as u64);
					let t59 = splat(x26.wrapping_add(j as u32));
					let t60 = i5746d1522e15dae0(l, lid0, splat(u32::MAX), t58, t59);
					t56[j] = vgetq_lane_u32::<0>(t60[0]);
					t56[8 + j] = vgetq_lane_u32::<0>(t60[2]);
				}
				t53 = regs4(t56);
			} else {
				t53 = i5746d1522e15dae0(l, lid0, t50, x16, t49);
			}
			let t61 = splat64(0u64);
			let t62 = ie9a40efacb8c668a(l, lid0, t50, x18.as_mut_ptr() as *const u8, 0u32, x19, t53, t61, t0, 0i32);
			t51 = bsl_r(t50, t62, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		x27 = t51;
		let t63 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t64 = iota(0u32);
		x28_0 = ld_u32((t63.as_ptr() as *const u8) as *const u8, t64, 8);
		x28_4 = ld_u32((t63.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 8);
		let t65 = cne_r(x27, t0);
		if any(&t65) {
			let t66: R<4>;
			let t67 = bits(&t65);
			if t67.count_ones() <= 2 {
				let t68 = words4(x16);
				let mut t69 = [0u32; 16];
				let mut t70 = t67;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = splat64((((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8) as usize as u64);
					let t72 = splat(x26.wrapping_add(j as u32));
					let t73 = i5746d1522e15dae0(l, lid0, splat(u32::MAX), t71, t72);
					t69[j] = vgetq_lane_u32::<0>(t73[0]);
					t69[8 + j] = vgetq_lane_u32::<0>(t73[2]);
				}
				t66 = regs4(t69);
			} else {
				t66 = i5746d1522e15dae0(l, lid0, t65, x16, t49);
			}
			let t74 = splat(x23);
			let t75 = t74 + x24;
			let t76 = t75 + x28_0;
			let t77 = ie9a40efacb8c668a(l, lid0, t65, x18.as_mut_ptr() as *const u8, 0u32, x19, t66, x17, t76, x15_8 as i32);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `merge_seal_items_inner`.
pub(super) unsafe fn ifad56235bb6d36ad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = iefa17ee6a8d06f1b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rel_get`.
#[inline]
pub(super) unsafe fn ifae7371b4c1011fc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i942e173daab82931(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ifae9b95e5cbf8944(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_stats_items_n`.
pub(super) unsafe fn ifbeb7521439a16c4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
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
		let t22 = ic98630a5463dc2aa(l, lid0, t14, x8, t16);
		let t23: R<2>;
		let t24 = bits(&t14);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t28 = i3985493897ff55d0(l, lid0, splat(u32::MAX), t27);
				t25[j] = t28;
			}
			t23 = regs2(t25);
		} else {
			t23 = i2536748b5c1d2bee(l, lid0, t14, t22.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t23, t12);
	}
	res = t12;
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn ifc3460c32b5bc6b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
	let mut x10 = Z2;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 48u32);
	x6 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 80u32, 8u32);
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
			let t13: R<2> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<2> = lo(x10);
			let t18 = ge64(cat_w(t17, Z2), x3);
			let t19 = t16 & t18;
			let t20: R<2> = lo(x10);
			let t21 = lt64(cat_w(t20, Z2), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<2> = t22;
			if any(&t23) {
				let t25: R<2> = lo(x10);
				let t26 = cat_w(t25, Z2) - x3;
				let t27: R<2>;
				let t28 = bits(&t23);
				if t28.count_ones() <= 2 {
					let t29 = words4(t26);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = splat64((t29[8 + j] as u64) << 32 | t29[j] as u64);
						let t33 = i22ac91309745e595(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t32, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(32)));
						t30[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t27 = regs2(t30);
				} else {
					t27 = i2b38508513266efa(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				}
				t24 = bsl_r(t23, t27, t24);
			}
			let t34 = t12 & t24;
			{
				res = bsl_r(t34, x10, res);
				live = live & !t34;
			}
		}
		let t35 = t1 & live;
		let t36 = x8 + splat64(1u64);
		x8 = t36 & x5;
		t1 = t1 & live;
	}
	res
}

/// `src_less`.
pub(super) unsafe fn ifc5bb650e8ecd0bf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ic838f09841f96fa1(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r]))));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = t2 & t3;
	res = t1 | t4;
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn ifcc8e73c2f3f0142(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3d1da6b21d3d2044(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn ifdc090c5cd4618af(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> u32 {
	let mut x2: u32 = 0;
	let mut x1 = Z4;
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

/// `runs_claim`.
pub(super) unsafe fn ifdd8b38b53c3bef1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i1e5b5188ef48fa5e(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i1e5b5188ef48fa5e(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `room_add`.
pub(super) unsafe fn ife7e226d490039c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i44f9fda16b6d830d(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		live = live & !t2;
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = x3 + t3;
		let t5: R<2> = lo(t4);
		let t6 = x0 + cat_w(t5, Z2);
		x5 = lda_u32(t6, live);
		let mut t7 = live;
		loop {
			let t8 = splat(x4);
			let t9 = clt_r(t8, x5);
			let t10 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t11 = t9 & t10;
			t7 = t7 & t11;
			if !any(&t7) { break; }
			let t12 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
			let t13 = splat(32u32);
			let t14 = x3 + t13;
			let t15 = splat(4u32.wrapping_mul(x4));
			let t16 = t14 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			let t19 = lda_u32(t18, t7);
			let t20: R<2> = lo(t19);
			let t21 = (*x2)[t12] + cat_w(t20, Z2);
			(*x2)[t12] = bsl_w(t7, t21, (*x2)[t12]);
			let t22 = t7 & live;
			let t23 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `ukl_atomic_cas`.
pub(super) unsafe fn ife9d57c6dc79fc4e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))]);
	return res;
}

