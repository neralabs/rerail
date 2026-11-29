//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_f16_start`.
pub(super) unsafe fn i003052df39505918(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i66fa4e35146d4a88(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = i564707fa4b421b4f(l, lid0, live, t0, t2);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i004372f1b2c42eb8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z16; 5];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words8(x1);
				let mut x1_j: u32 = t8[j];
				let t9 = words16(x3);
				let mut x3_j: *const u8 = ((t9[32 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8;
				let t10 = words16(x4);
				let mut x4_j: u64 = (t10[32 + j] as u64) << 32 | t10[j] as u64;
				let t11 = words16(x5);
				let mut x5_j: u64 = (t11[32 + j] as u64) << 32 | t11[j] as u64;
				let t12 = words16(x6);
				let mut x6_j: u64 = (t12[32 + j] as u64) << 32 | t12[j] as u64;
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u64).unwrap_or(0);
					if (((x3_j.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t13 = words16(x4);
				t13[j] = x4_j as u32;
				t13[32 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs16(t13);
				let mut t14 = words16(x5);
				t14[j] = x5_j as u32;
				t14[32 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs16(t14);
				let mut t15 = words16(x6);
				t15[j] = x6_j as u32;
				t15[32 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs16(t15);
			}
			break;
		}
		let t16 = lt64(x4, x5);
		t5 = t5 & t16;
		if !any(&t5) { break; }
		let t17 = x4 + x5;
		let t18 = splat(2u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t17[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t17[8]); vst1q_u32(t19yl.as_mut_ptr().add(0), t18[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t17[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t17[9]); vst1q_u32(t19yl.as_mut_ptr().add(4), t18[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(8), t17[2]); vst1q_u32(t19xh.as_mut_ptr().add(8), t17[10]); vst1q_u32(t19yl.as_mut_ptr().add(8), t18[2]); vst1q_u32(t19yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(12), t17[3]); vst1q_u32(t19xh.as_mut_ptr().add(12), t17[11]); vst1q_u32(t19yl.as_mut_ptr().add(12), t18[3]); vst1q_u32(t19yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(16), t17[4]); vst1q_u32(t19xh.as_mut_ptr().add(16), t17[12]); vst1q_u32(t19yl.as_mut_ptr().add(16), t18[4]); vst1q_u32(t19yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(20), t17[5]); vst1q_u32(t19xh.as_mut_ptr().add(20), t17[13]); vst1q_u32(t19yl.as_mut_ptr().add(20), t18[5]); vst1q_u32(t19yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(24), t17[6]); vst1q_u32(t19xh.as_mut_ptr().add(24), t17[14]); vst1q_u32(t19yl.as_mut_ptr().add(24), t18[6]); vst1q_u32(t19yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(28), t17[7]); vst1q_u32(t19xh.as_mut_ptr().add(28), t17[15]); vst1q_u32(t19yl.as_mut_ptr().add(28), t18[7]); vst1q_u32(t19yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as u64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as u64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: R<8> = R([vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4)), vld1q_u32(t19xl.as_ptr().add(8)), vld1q_u32(t19xl.as_ptr().add(12)), vld1q_u32(t19xl.as_ptr().add(16)), vld1q_u32(t19xl.as_ptr().add(20)), vld1q_u32(t19xl.as_ptr().add(24)), vld1q_u32(t19xl.as_ptr().add(28))]);
		let t21: R<8> = R([vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4)), vld1q_u32(t19xh.as_ptr().add(8)), vld1q_u32(t19xh.as_ptr().add(12)), vld1q_u32(t19xh.as_ptr().add(16)), vld1q_u32(t19xh.as_ptr().add(20)), vld1q_u32(t19xh.as_ptr().add(24)), vld1q_u32(t19xh.as_ptr().add(28))]);
		x6 = cat_w(t20, t21);
		let t22 = x6 * splat64(32u64);
		let t23 = x3 + t22;
		let t24 = lda_u32(t23, t5);
		let t25 = clt_r(t24, x1);
		let t26 = t5 & t25;
		{
			let t27 = x6 + splat64(1u64);
			x4 = bsl_w(t26, t27, x4);
		}
		let t28 = t5 & !t25;
		{
			x5 = bsl_w(t28, x6, x5);
		}
	}
	let t29 = lt64(x4, x2);
	let t30 = x4 * splat64(32u64);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33 = ceq_r(t32, x1);
	let t34 = t29 & t33;
	let mut t35 = Z16;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38 = x4 * splat64(32u64);
		let t39 = x3 + t38;
		t35 = bsl_w(t36, t39, t35);
	}
	{
		t35 = bsl_w(t37, t4, t35);
	}
	res = t35;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i00526e397d2d571a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i4020ca69da67609f(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i9f4b759c72a7bdff(l, lid0, live, t4, x1, x2);
	return res;
}

/// `intern_hash_inner`.
pub(super) unsafe fn i007351f59b1d01c0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9, mut x13, mut x14] = [Z8; 4];
	let [mut x15, mut x16] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<8> = t6;
	if any(&t7) {
		let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t11 = iabc8901102be4afc(l, lid0, live, arg0, arg1, arg2);
		let t12 = splat64(arg0 as usize as u64);
		let t13 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = id82e3f7ba45cd0d0(l, lid0, live, t12, t13);
		let t15 = ia9128b6d8edd236c(l, lid0, live, t14);
		let t16 = iota(0u32);
		let t17: R<8> = R(core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168))));
		let t18: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168))));
		let t19 = cat_w(lo(t17), lo(t18));
		let t20 = splat64((t11.as_ptr() as *const u8) as usize as u64) + t19;
		let t21 = cat_w(lo(t20), hi(t20));
		let t22 = icdc91f0bf223c44b(l, lid0, live, t21, x9);
		x13 = t0;
		x14 = t0;
		let t23 = ix_on(live, t16);
		let t24 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t23, 56);
		let t25 = tst_r(t24, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = ifff0e55fca281248(l, lid0, t26, t22.as_ptr() as *const u8, 0u32);
			let t28 = i8306e8a9eaaa8f6f(l, lid0, t26, t15.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t27);
			x13 = bsl_r(t26, t28, x13);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(x13, t29);
			let t31 = t26 & t30;
			if any(&t31) {
				let t32 = ix_on(t31, t16);
				let t33 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t32, 56);
				let t34 = tst_r(t33, t33);
				let mut t35 = Z8;
				let t36 = t31 & t34;
				let t37 = t31 & !t34;
				{
					t35 = bsl_r(t36, t29, t35);
				}
				{
					let t38 = splat(4294967294u32);
					t35 = bsl_r(t37, t38, t35);
				}
				x13 = bsl_r(t31, t35, x13);
			}
		}
		let t39 = ix_on(live, t16);
		let t40 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t39, 56);
		let t41 = tst_r(t40, t40);
		let t42 = live & t41;
		if any(&t42) {
			let t43 = ifff0e55fca281248(l, lid0, t42, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			let t44 = i8306e8a9eaaa8f6f(l, lid0, t42, t15.as_ptr() as *const u8, 0u32, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t43);
			x14 = bsl_r(t42, t44, x14);
			let t45 = splat(4294967295u32);
			let t46 = ceq_r(x14, t45);
			let t47 = t42 & t46;
			{
				x14 = bsl_r(t47, t45, x14);
			}
		}
		let t48 = splat64(arg0 as usize as u64);
		let t49 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = id82e3f7ba45cd0d0(l, lid0, live, t48, t49);
		let t50 = addrs_w(x15, live);
		let t51: R<8> = R(core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168))));
		let t52: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168))));
		let t53 = cat_w(lo(t51), lo(t52));
		let t54 = splat64((t11.as_ptr() as *const u8) as usize as u64) + t53;
		let t55 = cat_w(lo(t54), hi(t54));
		x16 = i07e93547c08fa5dd(l, lid0, live, t55, x9);
		let t56 = x15 + x16;
		sta_u32(t56, live, x13);
		let t57 = x16 + splat64(4u64);
		let t58 = x15 + t57;
		sta_u32(t58, live, x14);
	}
}

/// `ix_entry`.
pub(super) unsafe fn i009f935663b809d0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = t2 + t3;
	let t5 = iffbd4ad78b670a46(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7 = x2 * t6;
	res = t5 + t7;
	return res;
}

/// `replace_rows_replace_items_inner`.
pub(super) unsafe fn i01248c1e8edf2277(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = iff1ba919eb12487c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_char`.
pub(super) unsafe fn i013be842b569b9f4(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = t3 & t5;
	res = t1 | t6;
	return res;
}

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn i017b64c6f4629398(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i31231b97ab777833(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i01df079cbbde449d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32, x3: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x6, mut x7] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	x4 = i22b455d85a3bd4a2(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x2);
	x5 = i113c7bc341762bfa(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = i3da65023e93e3119(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = t3 * x4;
	let t5 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z16;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = i82fb84bf7da07279(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i02e087f98f40882c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: &mut R<8>, x4: R<8>, x5: u32) {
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
		let t5 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z8;
		let t9 = t7 + t8;
		let t10: R<8> = lo(t9);
		let t11 = x0 + cat_w(t10, Z8);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[t12], t13);
		let mut t15 = Z8;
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
		let t24: R<8> = lo(t23);
		let t25 = x0 + cat_w(t24, Z8);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<8> = lo(t28);
	let t30 = x0 + cat_w(t29, Z8);
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = x1 + t32;
	let t34: R<8> = lo(t33);
	let t35 = x0 + cat_w(t34, Z8);
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = x1 + t36;
	i0bd272bbcaad3414(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `sk_labels_begin`.
pub(super) unsafe fn i03b0e80c1ba447e1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(48u64);
	let t1 = splat64(128u64);
	sta_u64(t0, live, t1);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		let t2 = x0 + splat64(18768u64);
		let t3 = t2 + splat64((x1 as u64).wrapping_mul(16u64));
		let t4 = t3 + splat64(0u64.wrapping_mul(8u64));
		let t5 = splat64((-1i64) as u64);
		sta_u64(t4, live, t5);
		let t6 = x0 + splat64(18768u64);
		let t7 = t6 + splat64((x1 as u64).wrapping_mul(16u64));
		let t8 = t7 + splat64(1u64.wrapping_mul(8u64));
		let t9 = splat64(0i64 as u64);
		sta_u64(t8, live, t9);
		let t10 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t11 = x0 + splat64(72u64);
	let t12 = splat64(0u64);
	sta_u64(t11, live, t12);
	let t13 = x0 + splat64(64u64);
	sta_u64(t13, live, t12);
	let t14 = x0 + splat64(56u64);
	sta_u64(t14, live, t12);
	let t15 = x0 + splat64(8u64);
	let t16 = splat64(2u64);
	sta_u64(t15, live, t16);
	let t17 = x0 + splat64(16u64);
	let t18 = splat64(18446744073709551615u64);
	sta_u64(t17, live, t18);
}

/// `kctx`.
pub(super) unsafe fn i03dff7decfc8a3fc(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 32] {
	let [mut x1_8, mut x1_12] = [Z8; 2];
	let mut x1_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 32];
	let t6 = words16(x1_0);
	let t7 = words8(x1_8);
	let t8 = words8(x1_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i03e2dd0d610f39d0(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: R<16>, x2: *const u8) -> R<8> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z8; 3];
	let [mut x4, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i07243da93d941e07(l, lid0, live, x0, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z16;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<16>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t12 = idb7d0d1b3e2b3bad(l, lid0, splat(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = idb7d0d1b3e2b3bad(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = idb7d0d1b3e2b3bad(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i03f4523147b2b9a4(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = Z8;
		let t16 = cne_r(t14, t15);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = t16 & t18;
		t13 = t13 & t19;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			let t21 = splat(x9);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = ge64(x4, x5);
			let t24 = splat64(x3) + x4;
			let t25 = cat_w(t20, t20);
			let t26 = t24 & t25;
			let t27 = splat64(a1 as usize as u64) + t26;
			let t28 = lda_u8(t27, t20);
			let t29: R<8> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t23 | t32;
			let t34 = t20 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t20 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4 + splat64(1u64);
			let t39 = x4;
			x4 = bsl_w(t36, t38, x4);
			t20 = t20 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t40 = Z8;
		let t41 = ceq_r(x8, t40);
		let t42 = eq64(x4, x5);
		let t43 = t41 & t42;
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `text_next`.
pub(super) unsafe fn i03f4523147b2b9a4(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: &mut R<8>, x2: &mut R<8>) -> R<8> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t0);
	let t2 = live & t1;
	{
		let t3 = Z8;
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
		let t5 = splat(1u32);
		let t6 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t5;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: R<8> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r])));
		let t11 = live & t10;
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = Z8;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = Z8;
				let t20 = t16 & t18;
				let t21 = t16 & !t18;
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = Z8;
					let t26 = t21 & t24;
					let t27 = t21 & !t24;
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t0);
				let t34 = t32 & t33;
				t30 = t30 & t34;
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<8> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] | t39;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
				let t41 = t30 & live;
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = live & !t11;
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t0);
			let t44 = live & t43;
			if any(&t44) {
				let t45 = i55193ebbd98c819e(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = live & !t44;
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t50: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r])));
				let t51: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r])));
				let t52: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r])));
				let t53: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r])));
				let t54: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r])));
				let t55: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r])));
				let t56 = t55;
				't57: {
					let t58: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z))));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i55193ebbd98c819e(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = live & !t58;
					}
					let t61: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1)))));
					if any(&t61) {
						let t62 = i55193ebbd98c819e(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = live & !t61;
					}
					let t63: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2)))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i55193ebbd98c819e(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = live & !t63;
					}
					let t66: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3)))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i55193ebbd98c819e(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = live & !t66;
					}
					let t69: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4)))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i55193ebbd98c819e(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = live & !t69;
					}
					let t72: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5)))));
					if any(&t72) {
						let t73 = i90378d80124b05bb(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = Z8;
						let t77 = t72 & t75;
						let t78 = t72 & !t75;
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = i55193ebbd98c819e(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = live & !t72;
					}
					let t80: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6)))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
						let t82 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] - t5;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
						let t83 = i55193ebbd98c819e(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = live & !t80;
					}
				}
			}
		}
	}
	res
}

/// `order_seal_inner`.
pub(super) unsafe fn i03f6a26afcce1681(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9, mut x10_100, mut x10_112] = [Z8; 4];
	let mut x11 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie9a57a23f1c271f6(l, lid0, live, arg0, arg1, arg2);
		let t11 = iota(0u32);
		let t12 = ix_on(live, t11);
		x10_100 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(100) as *const u8, t12, 128);
		let t13 = ix_on(live, t11);
		x10_112 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112) as *const u8, t13, 128);
		let t14 = splat64(arg0 as usize as u64);
		let t15 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = id82e3f7ba45cd0d0(l, lid0, live, t14, t15);
		let t16 = addrs_w(x11, live);
		let t17 = splat(384u32);
		let t18 = x10_112 - t17;
		let t19 = x11 + splat64(352u64);
		let t20: [usize; 32] = core::array::from_fn(|j| t16[j].wrapping_add(352u64 as u64 as usize));
		let t21 = cat_w(lo(t18), Z8);
		sta_u64(t19, live, t21);
		i7523879db9252f41(l, lid0, live, x11, x10_100);
	}
}

/// `sk_ranks_begin`.
pub(super) unsafe fn i0413707e344e4ec6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		let t0 = x0 + splat64(51536u64);
		let t1 = t0 + splat64((x1 as u64).wrapping_mul(4u64));
		let t2 = Z8;
		sta_u32(t1, live, t2);
		let t3 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `consolidate_seal_items_inner`.
pub(super) unsafe fn i04ab64589f5e1ab2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i288e31ac571692e0(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn i04afffa580980fd5(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [Z8; 2];
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	x10 = Z8;
	x11 = 0u32;
	loop {
		let t7 = splat(x11);
		let t8 = clt_r(t7, x9);
		let t9 = t8 & live;
		if !any(&t9) { break; }
		let t10 = x6 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64);
		let t11: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		x10 = x10 + t12;
		let t13 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t14 = splat(4u32);
	let t15 = t14 * x9;
	let t16 = splat(400u32);
	let t17 = t16 + t15;
	let t18: R<8> = lo(t17);
	let t19 = x6 + cat_w(t18, Z8);
	sta_u32(t19, live, x10);
	res = x9;
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i04d2db66c61016a2(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>, x2: R<16>) -> R<8> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words16(x2);
				let mut x2_j: *const u8 = ((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8;
				let t5 = words16(x3);
				let mut x3_j: u64 = (t5[32 + j] as u64) << 32 | t5[j] as u64;
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x1_j) { break; }
					x3_j = x3_j | ((x2_j.wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4_j) as u64) as u32);
					let t6 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t7 = words16(x3);
				t7[j] = x3_j as u32;
				t7[32 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs16(t7);
			}
			break;
		}
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10 = x2 + splat64((x4 as u64).wrapping_mul(4u64));
		let t11 = lda_u32(t10, t0);
		let t12: R<8> = lo(t11);
		let t13 = shl64(cat_w(t12, Z8), (16u32.wrapping_mul(x4) as u64) as u32);
		let t14 = x3 | t13;
		x3 = bsl_w(t0, t14, x3);
		let t15 = t0 & live;
		let t16 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t17: R<8> = lo(x1);
	let t18 = shl64(cat_w(t17, Z8), 40u64 as u32);
	let t19: R<8> = lo(x0);
	let t20 = cat_w(t19, Z8) ^ t18;
	x5 = t20 * splat64(11400714819323198485u64);
	let t21 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t21;
	let t22 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t22;
	let t23 = shr64(x5, 32u64 as u32);
	res = lo(t23);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i052151a2b7a975b9(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z16;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = i00526e397d2d571a(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i06021d0416643402(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: u32, x3: R<16>) {
	let mut x4 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z8;
	let t4 = cne_r(t2, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<8> = lo(t7);
		let t9 = x4 + cat_w(t8, Z8);
		let t10 = x0 + t9;
		sta_u64(t10, live, x3);
	} else {
		let t11: R<8> = lo(x3);
		let t12 = splat(4u32);
		let t13 = t12 * x1;
		let t14: R<8> = lo(t13);
		let t15 = x4 + cat_w(t14, Z8);
		let t16 = x0 + t15;
		sta_u32(t16, live, t11);
	}
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn i063b44a474ee4472(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = iffe53c5015efba94(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i065a23e416a6a2b4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i01df079cbbde449d(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i06c3bb2863700b31(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ic420e9494cae204d(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = i564707fa4b421b4f(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 8) as *mut R<8>));
	return res;
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn i07243da93d941e07(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: u32, x2: u32) -> u64 {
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

/// `killed_above`.
pub(super) unsafe fn i075cc1cd81740955(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<16>, x3: R<8>) -> R<8> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i63a91bab19f971f4(l, lid0, t0, x0b.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x0i, x2, x3);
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

/// `clif_rows_get`.
pub(super) unsafe fn i076ff3975af3242f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let [mut x4, mut x8, mut x9] = [Z16; 3];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z8;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64(8u64);
	let t2 = x0 + t1;
	x7 = lda_u32(t2, live);
	x8 = i2611d476ee2d1e54(l, lid0, live, x0, x4, x6);
	x9 = i223666911282dc57(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn i0774cfecc8e4cc2c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i50e4676829f81f2a(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z8;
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

/// `rr_sym_at`.
pub(super) unsafe fn i07e93547c08fa5dd(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = t1 + splat64(344u64);
	let t3 = lda_u32(t2, live);
	let t4 = x0 + splat64(16u64);
	let t5 = lda_u64(t4, live);
	let t6 = t5 + splat64(348u64);
	let t7 = lda_u32(t6, live);
	let t8 = t3 + t7;
	let t9 = splat(7u32);
	let t10 = t8 + t9;
	let t11 = splat(!7u32);
	let t12 = t10 & t11;
	let t13 = splat(488u32);
	let t14 = t13 + t12;
	let t15 = splat(8u32);
	let t16 = t15 * x1;
	let t17 = t14 + t16;
	res = cat_w(lo(t17), Z8);
	return res;
}

/// `consolidate_place_inner`.
pub(super) unsafe fn i08b16608567281db(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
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
	let t16 = ie5864b40441d90c9(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	i159e372223df2191(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i0ab755b231253cb0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i288d9609b903dff8(l, lid0, live, x0, x1, x2);
	let t1 = i3ab814a9fa019e6a(l, lid0, live, x0, t0);
	res = icfcc48fd3f9f5ed6(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `clif_rows_put`.
pub(super) unsafe fn i0b185409bb717986(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: u32, x4: R<16>) -> R<8> {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x27] = [Z8; 13];
	let [mut x5, mut x8, mut x10, mut x25] = [Z16; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x5 = t0;
	let t1 = Z8;
	x6 = t1;
	x7 = 0u32;
	x8 = t0;
	x9 = t1;
	x10 = t0;
	x11 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x5 + splat64(4u64);
	let t3 = x0 + t2;
	x12 = lda_u32(t3, live);
	let t4 = x5 + splat64(20u64);
	let t5 = x0 + t4;
	x13 = lda_u32(t5, live);
	let t6 = clt_r(x6, x12);
	x14 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t7 = splat(x7);
	let t8 = clt_r(t7, x13);
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r])));
	let t9 = x14 & x15;
	x16 = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x16, t10);
	let t12 = live & t11;
	{
		x10 = ie0be9d22a516f109(l, lid0, t12, x0, x5, x6, x7);
		x17 = i67a970fc84ba9e1e(l, lid0, t12, x0, x5, x7);
		let t13 = splat(4u32);
		let t14 = ceq_r(x17, t13);
		x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
		let t15 = cne_r(x18, t10);
		let t16 = t12 & t15;
		{
			x19 = lo(x8);
			let t17 = cat_w(lo(x19), Z8);
			i1a772e474caccd20(l, lid0, t16, x0, x10, t17);
			x20 = 1u32;
			x21 = x20;
			let t18 = splat(x21);
			x11 = bsl_r(t16, t18, x11);
		}
		let t19 = t12 & !t15;
		{
			i1bbc46fabca060e2(l, lid0, t19, x0, x10, x8);
			x22 = 1u32;
			x23 = x22;
			let t20 = splat(x23);
			x11 = bsl_r(t19, t20, x11);
		}
		x24 = x11;
		x9 = bsl_r(t12, x24, x9);
	}
	let t21 = live & !t11;
	{
		x25 = x5 + splat64(16u64);
		x26 = 1u32;
		x27 = ibf86d0504314e3c6(l, lid0, t21, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t22 = splat(x29);
		x9 = bsl_r(t21, t22, x9);
	}
	res = x9;
	return res;
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i0b1dd3814c300830(l: &Launch, lid0: u32, x0: u32, mut x1: R<16>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = Z16;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	x5 = x2 & 31u32;
	x6 = x2 >> 5;
	x7 = x3.checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		let t0 = i88236bb6eb66468f(l, lid0, x1, x8);
		x1 = i334935b70a5f8446(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z8;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let t5: R<8> = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<8> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = i0c1a991f3ed19ee8(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `replaced_one`.
pub(super) unsafe fn i0b70d9eead094989(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: R<16>, x3: R<8>, x4: u32, x5: u32, x6: R<16>, x7: R<8>) -> R<8> {
	let mut x8 = [[0u8; 112]; 32];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i692add01555605f3(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: R<8> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r]))));
	let t3 = live & t2;
	{
		let t4 = Z8;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = Z8;
		let t6 = i3030b5bb4997407d(l, lid0, live, x2, x3, t5);
		let t7 = i11adeac4ce794e32(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = iaf24b82921555732(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = t15 & t17;
			if !any(&t15) { break; }
			let t18 = idcd04cb591c3a17b(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, t5, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			let t21: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
			let t22: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t23;
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = iaf24b82921555732(l, lid0, t20, t25);
			t15 = t15 & live;
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i3030b5bb4997407d(l, lid0, live, x2, x3, t5);
				let t27 = i11adeac4ce794e32(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
				let t30: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t31;
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = iaf24b82921555732(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = t34 & t36;
					if !any(&t34) { break; }
					let t37 = idcd04cb591c3a17b(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = t34 & t37;
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = t39 & t38;
						if any(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = x7 + x10;
								let t42 = splat64(arg0 as usize as u64);
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i0ab755b231253cb0(l, lid0, t38, t42, t43, x11, t44);
								ic3475f98e8ec8a03(l, lid0, t38, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = x7 + x10;
							let t48 = splat((-1i32) as u32);
							i60a6117cd69cc18e(l, lid0, t38, x6, t47, t48);
						}
						let t49 = x10;
						x10 = x10 - t38;
					}
					let t50 = t34 & live;
					let t51: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
					let t52: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = iaf24b82921555732(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = i866cfd77ea063483(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64(arg0 as usize as u64);
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = i93dc9b9e9d6f96a3(l, lid0, live, t56, t57, t58);
					let t60 = live & t59;
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = t61 & t60;
						if any(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = x7 + x10;
								let t64 = splat64(arg0 as usize as u64);
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i0ab755b231253cb0(l, lid0, t60, t64, t65, t66, t67);
								ic3475f98e8ec8a03(l, lid0, t60, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = x7 + x10;
							let t71 = splat((-1i32) as u32);
							i60a6117cd69cc18e(l, lid0, t60, x6, t70, t71);
						}
						let t72 = x10;
						x10 = x10 - t60;
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = t74 & live;
			if any(&t75) {
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = x7 + x10;
					let t77 = splat(x16);
					let t78 = i3030b5bb4997407d(l, lid0, live, x2, x3, t77);
					ic3475f98e8ec8a03(l, lid0, live, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = x7 + x10;
				let t81 = splat(1i32 as u32);
				i60a6117cd69cc18e(l, lid0, live, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = x10 + t82;
			res = bsl_r(live, t83, res);
			live = live & !live;
		}
	}
	res
}

/// `span_set`.
pub(super) unsafe fn i0bd272bbcaad3414(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>, x4: u32) {
	let mut x5 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z8);
	let t2 = Z8;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<8> = lo(x2);
		let t9 = cat_w(t8, Z8) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[8]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[9]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		vst1q_u32(t13xl.as_mut_ptr().add(8), t9[2]); vst1q_u32(t13xh.as_mut_ptr().add(8), t9[10]); vst1q_u32(t13yl.as_mut_ptr().add(8), t11[2]); vst1q_u32(t13yh.as_mut_ptr().add(8), t12[2]);
		vst1q_u32(t13xl.as_mut_ptr().add(12), t9[3]); vst1q_u32(t13xh.as_mut_ptr().add(12), t9[11]); vst1q_u32(t13yl.as_mut_ptr().add(12), t11[3]); vst1q_u32(t13yh.as_mut_ptr().add(12), t12[3]);
		vst1q_u32(t13xl.as_mut_ptr().add(16), t9[4]); vst1q_u32(t13xh.as_mut_ptr().add(16), t9[12]); vst1q_u32(t13yl.as_mut_ptr().add(16), t11[4]); vst1q_u32(t13yh.as_mut_ptr().add(16), t12[4]);
		vst1q_u32(t13xl.as_mut_ptr().add(20), t9[5]); vst1q_u32(t13xh.as_mut_ptr().add(20), t9[13]); vst1q_u32(t13yl.as_mut_ptr().add(20), t11[5]); vst1q_u32(t13yh.as_mut_ptr().add(20), t12[5]);
		vst1q_u32(t13xl.as_mut_ptr().add(24), t9[6]); vst1q_u32(t13xh.as_mut_ptr().add(24), t9[14]); vst1q_u32(t13yl.as_mut_ptr().add(24), t11[6]); vst1q_u32(t13yh.as_mut_ptr().add(24), t12[6]);
		vst1q_u32(t13xl.as_mut_ptr().add(28), t9[7]); vst1q_u32(t13xh.as_mut_ptr().add(28), t9[15]); vst1q_u32(t13yl.as_mut_ptr().add(28), t11[7]); vst1q_u32(t13yh.as_mut_ptr().add(28), t12[7]);
		for j in 0..32 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<8> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4)), vld1q_u32(t13xl.as_ptr().add(8)), vld1q_u32(t13xl.as_ptr().add(12)), vld1q_u32(t13xl.as_ptr().add(16)), vld1q_u32(t13xl.as_ptr().add(20)), vld1q_u32(t13xl.as_ptr().add(24)), vld1q_u32(t13xl.as_ptr().add(28))]);
		let t15: R<8> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4)), vld1q_u32(t13xh.as_ptr().add(8)), vld1q_u32(t13xh.as_ptr().add(12)), vld1q_u32(t13xh.as_ptr().add(16)), vld1q_u32(t13xh.as_ptr().add(20)), vld1q_u32(t13xh.as_ptr().add(24)), vld1q_u32(t13xh.as_ptr().add(28))]);
		let t16 = cat_w(t14, t15);
		let t17: R<8> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18: R<8> = lo(x1);
	let t19 = x0 + cat_w(t18, Z8);
	sta_u32(t19, live, t4);
	let t20 = splat(4u32);
	let t21 = x1 + t20;
	let t22: R<8> = lo(t21);
	let t23 = x0 + cat_w(t22, Z8);
	sta_u32(t23, live, x3);
}

/// `ukl_reduce64`.
pub(super) unsafe fn i0c1a991f3ed19ee8(l: &Launch, lid0: u32, x0: u32, x1: R<16>, x2: R<16>) -> R<16> {
	let mut x3 = Z8;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = Z16;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words16(t1);
		t0 = { let j = 0usize; ((t3[32 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = Z16;
		let t5 = !x3;
		{
			t4 = bsl_w(x3, x2, t4);
		}
		{
			t4 = bsl_w(t5, x1, t4);
		}
		let t6 = words16(t4);
		t0 = { let j = 0usize; ((t6[32 + j] as u64) << 32 | t6[j] as u64) };
	}
	res = splat64(t0);
	return res;
}

/// `consolidate_ranks_items_n`.
pub(super) unsafe fn i0cad3b0b1138c931(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = t17 + splat64(20u64);
		let t19 = lda_u32(t18, t14);
		let t20 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = iec923a33b47f9a1a(l, lid0, t14, t19, t20);
		let t22 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t26 = t24 * t25;
		let t27: R<8>;
		let t28 = bits(&t14);
		if t28.count_ones() <= 2 {
			let t29 = words8(t21);
			let t30 = words8(t26);
			let mut t31 = [0u32; 32];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = splat(t29[j]);
				let t34 = splat(t30[j]);
				let t35 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t33, t34);
				t31[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t27 = regs8(t31);
		} else {
			t27 = iec923a33b47f9a1a(l, lid0, t14, t21, t26);
		}
		t12 = bsl_r(t14, t27, t12);
	}
	res = t12;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i0cba2264dbfaccfc(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z16;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = x0 + splat64(48u64);
		let t9 = lda_u32(t8, t6);
		let t10 = ibacd5b0834692742(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `merge_passes_more`.
pub(super) unsafe fn i0ce59cbd39efebcb(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = id97c268fb67d6501(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i0eb0249c05870c3d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i66fa4e35146d4a88(l, lid0, live, x0, x1, x2);
	let t1 = i1fea676fe4aa6359(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i0efc027966246722(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: &mut [R<16>; 4], x3: &mut [R<8>; 6]) -> R<8> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i11adeac4ce794e32(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: R<8> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
	let t4: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i8d9a87fda95932f7(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = t8 & t10;
		if !any(&t8) { break; }
		let mut t11 = Z8;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i82fa59c1fe1c74d2(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = t12 & live;
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = !x6;
		let t23 = t8 & t22;
		if any(&t23) {
			t11 = t11 | t23;
		}
		let t24: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i82fa59c1fe1c74d2(l, lid0, t24, t25, t26, x5, t27);
			let t29: R<8> = lo(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64(arg0 as usize as u64);
			let t31 = splat(x1);
			let t32 = splat(5u32);
			let t33 = i82fa59c1fe1c74d2(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut R<16>)) = bsl_w(t24, t33, *((*x3).as_mut_ptr().add(2) as *mut R<16>));
			let t34 = splat64(arg0 as usize as u64);
			let t35 = splat(x1);
			let t36 = splat(6u32);
			let t37 = i82fa59c1fe1c74d2(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut R<16>)) = bsl_w(t24, t37, *((*x3).as_mut_ptr().add(4) as *mut R<16>));
			let t38 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = live & !t24;
		}
		let t39 = t8 & live;
		let t40: R<8> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
		let t41: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
		let t42 = cat_w(lo(t40), lo(t41));
		let t43 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t42;
		let t44 = cat_w(lo(t43), hi(t43));
		let t45 = i8d9a87fda95932f7(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = t8 & live;
	}
	if any(&live) {
		let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `rel_continue_far`.
pub(super) unsafe fn i0fc864fbecaacd45(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>, x4: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	sta_u32(t3, live, x4);
	let t4 = splat(208u32);
	let t5 = x1 + t4;
	let t6: R<8> = lo(t5);
	let t7 = x0 + cat_w(t6, Z8);
	sta_u32(t7, live, x2);
	let t8 = splat(144u32);
	let t9 = x1 + t8;
	let t10: R<8> = lo(t9);
	let t11 = x0 + cat_w(t10, Z8);
	let t12 = cat_w(lo(x3), Z8);
	sta_u64(t11, live, t12);
	let t13 = splat(4u32);
	let t14 = x1 + t13;
	let t15: R<8> = lo(t14);
	let t16 = x0 + cat_w(t15, Z8);
	let t17 = lda_u32(t16, live);
	let t18 = splat(82u32);
	let t19 = t17 | t18;
	sta_u32(t16, live, t19);
}

/// `cands_of`.
pub(super) unsafe fn i103b69312cabe75e(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 32] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [Z8; 5];
	let mut x5_16 = Z16;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i106ac38462bc3f5f(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i106ac38462bc3f5f(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = Z8;
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = t1 & t3;
		if !any(&t4) { break; }
		let t5 = splat64(arg0 as usize as u64);
		let t6 = id5833010f269c4c7(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = i5c582d5f67deb08d(l, lid0, splat(u32::MAX), x5_16);
		let t10 = if47e88e206054137(l, lid0, splat(u32::MAX), x5_16);
		let t11 = t9 - t10;
		x4 = x4 + t11;
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if a0 == 4294967295u32 { u32::MAX } else { 0 }), t13[r])));
	let mut t14 = Z8;
	let t15 = !x2_20;
	{
		let t16: u32;
		if ((x2_8) > (x2_12)) {
			t16 = x2_8;
		} else {
			t16 = x2_12;
		}
		let t17 = splat(t16);
		t14 = bsl_r(x2_20, t17, t14);
	}
	{
		let t18 = splat(x2_12.wrapping_sub(x2_8));
		let t19 = t18 + x4;
		t14 = bsl_r(t15, t19, t14);
	}
	x2_16 = t14;
	let mut t20 = [[0u8; 24]; 32];
	let t21 = words8(x2_16);
	let t22 = words8(x2_20);
	for j in 0..32 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned(t22[j] != 0); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..32 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `state_end`.
pub(super) unsafe fn i106ac38462bc3f5f(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = id5833010f269c4c7(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(31);
		let t8 = words8(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `intern_scan_items_inner`.
pub(super) unsafe fn i107a0196e56f1bc4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i3a115c8a34f3b4c5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn i109016f7db2f8aaa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [Z8; 6];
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
	let t23 = i2e6e3deea1f06701(l, lid0, splat(u32::MAX), x18);
	let t24 = cat_w(lo(t23), Z8);
	let t25 = ida023589e87e34fb(l, lid0, splat(u32::MAX), arg5, 2u32, t24);
	if !(t25) {
		return;
	}
	let t26 = ceq_r(x13, t0);
	let t27 = iota(x9);
	let t28 = ceq_r(t27, t0);
	let t29 = t26 & t28;
	if any(&t29) {
		let t30 = splat64(arg0 as usize as u64);
		let t31 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i14dcb7a8e787edf1(l, lid0, t29, t30, t31);
		let t33 = ia9128b6d8edd236c(l, lid0, t29, t32);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t34 = ifbb8f552ae6be899(l, lid0, t29, x17);
			let t35 = splat(3u32);
			let t36 = t34 - t35;
			let t37 = splat(x20);
			let t38 = t36 + t37;
			let t39 = i686cc659cedf39ca(l, lid0, t29, x17, t38);
			let t40 = i11fe9d432f1e9877(l, lid0, t29, t39.as_ptr() as *const u8, 0u32);
			x22 = ief7fe23a36253239(l, lid0, t29, t33.as_ptr() as *const u8, 0u32, t39.as_ptr() as *const u8, 0u32, t40);
			let t41 = splat(4294967295u32);
			let t42 = ceq_r(x22, t41);
			let mut t43 = Z8;
			let t44 = t29 & t42;
			let t45 = t29 & !t42;
			{
				t43 = bsl_r(t44, t0, t43);
			}
			{
				t43 = bsl_r(t45, x22, t43);
			}
			let t46 = x15 + splat64(384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
			let t47: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
			sta_u32(t46, t29, t43);
			let t48 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t49 = i593ba73f8ced2c7b(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = i89857f9d7f93f602(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t50 = live;
	loop {
		let t51 = iota(x26);
		let t52 = clt_r(t51, x25);
		t50 = t50 & t52;
		if !any(&t50) { break; }
		let t53 = iota(0u32);
		let t54: R<8> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(168))));
		let t55: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(168))));
		let t56 = cat_w(lo(t54), lo(t55));
		let t57 = splat64((t49.as_ptr() as *const u8) as usize as u64) + t56;
		let t58 = cat_w(lo(t57), hi(t57));
		let t59 = iefbbdf0acd43a834(l, lid0, t50, t58, t51);
		let mut t60 = Z8;
		let t61 = t50 & t59;
		let t62 = t50 & !t59;
		{
			let t63 = splat(1u32);
			t60 = bsl_r(t61, t63, t60);
		}
		{
			t60 = bsl_r(t62, t0, t60);
		}
		let t64 = x24 + t60;
		x24 = bsl_r(t50, t64, x24);
		let t65 = t50 & live;
		x26 = x26.wrapping_add(x10);
	}
	let t66 = i72356638ef934b81(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t66);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t67 = ceq_r(t27, t0);
		let t68 = live & t67;
		{
			let t69 = splat(4u32);
			let t70 = t69 * x13;
			let t71 = splat(400u32);
			let t72 = t71 + t70;
			let t73: R<8> = lo(t72);
			let t74 = x15 + cat_w(t73, Z8);
			sta_u32(t74, t68, x24);
		}
	}
}

/// `order_fences_inner`.
pub(super) unsafe fn i109b743638e879d6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x11 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie9a57a23f1c271f6(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t15, 128);
		let t17 = splat(4u32);
		let t18 = t17 * x9;
		let t19 = splat(64u32);
		let t20 = t18 * t19;
		let t21 = t16 + t20;
		let t22: R<8> = lo(t21);
		let t23 = x11 + cat_w(t22, Z8);
		let t24 = lda_u32(t23, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t25, 128);
		let t27 = i3973a44b69655956(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t24, t26);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t28, 128);
		let t30 = splat(8u32);
		let t31 = t30 * x9;
		let t32 = t29 + t31;
		let t33: R<8> = lo(t32);
		let t34 = x11 + cat_w(t33, Z8);
		sta_u64(t34, live, t27);
	}
}

/// `ix_place_pass`.
pub(super) unsafe fn i10f894a50368fb66(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: u32, x3: R<16>, x4: R<8>, x5: R<8>, x6: R<8>, x7: R<8>) {
	let [mut x8, mut x9] = [Z8; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = ifcdb611415f47ad9(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = icc0bded01d26610c(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<8> = lo(t4);
	let t6 = x3 + cat_w(t5, Z8);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = i79d374d9f16c5b0b(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<8> = lo(t12);
	let t14 = x3 + cat_w(t13, Z8);
	sta_u32(t14, live, t7);
}

/// `sk_decode_in`.
pub(super) unsafe fn i1104dab77c5d81e2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>, x4: bool) -> R<8> {
	let mut x5 = [[0u8; 24]; 32];
	let mut x16 = [[0u8; 24]; 32];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u64 = 0;
	let mut x17: u64 = 0;
	let mut x19: u64 = 0;
	let mut x22: u64 = 0;
	let mut x6 = Z8;
	let [mut x9, mut x12, mut x14, mut x15, mut x18, mut x20, mut x21, mut x23] = [Z16; 8];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, x1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words8(t1);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words8(t1);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t6 = words8(t1);
	stj_u8(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t6[j] as usize * 24));
	let t7 = i7594e692bdd6a232(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t8 = splat(1u32);
	let t9 = cne_r(t7, t8);
	let t10 = t9 & live;
	if any(&t10) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x6 = i7594e692bdd6a232(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	ie4ca7f581dc0d771(l, lid0, live, x0);
	let t11 = i83503d7384e369e9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	sta_u64(x0, live, t11);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t12 = i7594e692bdd6a232(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t13 = x0 + splat64(80u64);
		let t14 = t13 + splat64(x7 as u64);
		sta_u8(t14, live, t12);
		let t15 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t16 = i83503d7384e369e9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t17 = i7459d2a85eb4ec94(l, lid0, live, t16);
		let t18: R<8> = lo(t17);
		let t19 = x0 + splat64(336u64);
		let t20 = t19 + splat64((x8 as u64).wrapping_mul(4u64));
		sta_u32(t20, live, t18);
		let t21 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i83503d7384e369e9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t22 = ix_on(live, t1);
	let t23 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t22, 24);
	let t24: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t23[r])));
	let t25 = t24 & live;
	if any(&t25) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t26 = Z8;
	let t27 = ceq_r(x6, t26);
	let t28 = t27 & live;
	if any(&t28) {
		let t29 = lt64(splat64(64u64), x9);
		let t30 = t29 & live;
		if any(&t30) {
			res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			let t31 = lt64(splat64(x10 as u64), x9);
			let t32 = t31 & live;
			if !any(&t32) { break; }
			let t33 = i83503d7384e369e9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t34 = i7459d2a85eb4ec94(l, lid0, live, t33);
			let t35 = x0 + splat64(1360u64);
			let t36 = t35 + splat64((x10 as u64).wrapping_mul(16u64));
			let t37 = t36 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t37, live, t34);
			let t38 = i83503d7384e369e9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t39 = x0 + splat64(1360u64);
			let t40 = t39 + splat64((x10 as u64).wrapping_mul(16u64));
			let t41 = t40 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t41, live, t38);
			let t42 = x0 + splat64(16u64);
			let t43 = splat64(x10.wrapping_add(1u32) as u64);
			sta_u64(t42, live, t43);
			let t44 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		let t45 = ceq_r(x6, t8);
		let t46 = t45 & live;
		if any(&t46) {
			let t47 = i83503d7384e369e9(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t48 = i7459d2a85eb4ec94(l, lid0, live, t47);
			let t49 = x0 + splat64(24u64);
			sta_u64(t49, live, t48);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					let t50 = x0 + splat64(2384u64);
					let t51 = t50 + splat64((x11 as u64).wrapping_mul(4u64));
					sta_u32(t51, live, t26);
					let t52 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			let t53 = x0 + splat64(40u64);
			let t54 = splat64(0u64);
			sta_u64(t53, live, t54);
			let t55 = x0 + splat64(32u64);
			sta_u64(t55, live, t54);
			x12 = t54;
			x13 = 0u64;
			let mut t56 = live;
			loop {
				let t57 = lt64(splat64(x13), x9);
				t56 = t56 & t57;
				if !any(&t56) { break; }
				x14 = i83503d7384e369e9(l, lid0, t56, x5.as_mut_ptr() as *const u8, 0u32);
				x12 = x12 + x14;
				let t58 = eq64(x14, splat64(0u64));
				let t59: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 > 0u64 { u32::MAX } else { 0 }), t58[r])));
				let t60 = ge64(x12, splat64(4096u64));
				let t61 = t59 | t60;
				let t62 = t61 & t56;
				if any(&t62) {
					let t63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t63, res);
					live = live & !t56;
				}
				let t64 = t56 & live;
				if any(&t64) {
					x15 = i83503d7384e369e9(l, lid0, t56, x5.as_mut_ptr() as *const u8, 0u32);
					let t65: R<8> = lo(x15);
					let t66 = x0 + splat64(2384u64);
					let t67 = x12 * splat64(4u64);
					let t68 = t66 + t67;
					sta_u32(t68, t56, t65);
					let t69 = x0 + splat64(32u64);
					let t70 = lda_u64(t69, t56);
					let t71 = t70;
					let t72 = t70 + splat64(1u64);
					sta_u64(t69, t56, t72);
					let t73 = x0 + splat64(40u64);
					let t74 = lda_u64(t73, t56);
					let t75 = x15 * x15;
					let t76 = t74 + t75;
					sta_u64(t73, t56, t76);
				}
				let t77 = t56 & live;
				let t78 = x13;
				x13 = x13.wrapping_add(1u64);
				t56 = t56 & live;
			}
			if any(&live) {
				let t79 = x0 + splat64(8u64);
				let t80 = splat64(1u64);
				sta_u64(t79, live, t80);
				let t81 = x0 + splat64(16u64);
				let t82 = splat64(18446744073709551615u64);
				sta_u64(t81, live, t82);
			}
		} else {
			let t83 = splat(2u32);
			let t84 = ceq_r(x6, t83);
			let t85 = t84 & live;
			if any(&t85) {
				let t86 = words8(live);
				for j in 0..32 { if t86[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t87 = live;
				loop {
					let t88 = lt64(splat64(x17), x9);
					t87 = t87 & t88;
					if !any(&t87) { break; }
					x18 = i83503d7384e369e9(l, lid0, t87, x5.as_mut_ptr() as *const u8, 0u32);
					let t89 = i83503d7384e369e9(l, lid0, t87, x5.as_mut_ptr() as *const u8, 0u32);
					let t90 = i49c910f5b3ad1f9e(l, lid0, t87, x18);
					let t91 = !t90;
					let t92 = t91 & t87;
					if any(&t92) {
						let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t87, t93, res);
						live = live & !t87;
					}
					let t94 = t87 & live;
					let t95 = x17;
					x17 = x17.wrapping_add(1u64);
					t87 = t87 & live;
				}
				if any(&live) {
					let t96 = lt64(splat64(1024u64), x9);
					let t97 = ix_on(live, t1);
					let t98 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t97, 24);
					let t99: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t98[r])));
					let t100 = t96 | t99;
					let t101 = t100 & live;
					if any(&t101) {
						let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t102, res);
						return res;
					}
					i03b0e80c1ba447e1(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						let t103 = lt64(splat64(x19), x9);
						let t104 = t103 & live;
						if !any(&t104) { break; }
						x20 = i83503d7384e369e9(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
						let t105 = i83503d7384e369e9(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
						i76d9df8845de5692(l, lid0, live, x0, x20, t105);
						let t106 = x19;
						x19 = x19.wrapping_add(1u64);
					}
				}
			} else {
				let t107 = splat(3u32);
				let t108 = ceq_r(x6, t107);
				let t109 = t108 & live;
				if any(&t109) {
					if !(x4) {
						i0413707e344e4ec6(l, lid0, live, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t110 = live;
					loop {
						let t111 = lt64(splat64(x22), x9);
						t110 = t110 & t111;
						if !any(&t110) { break; }
						x23 = i83503d7384e369e9(l, lid0, t110, x5.as_mut_ptr() as *const u8, 0u32);
						x21 = x21 + x23;
						let t112 = eq64(x23, splat64(0u64));
						let t113: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x22 > 0u64 { u32::MAX } else { 0 }), t112[r])));
						let t114 = ge64(x21, splat64(8192u64));
						let t115 = t113 | t114;
						let t116 = t115 & t110;
						if any(&t116) {
							let t117 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t110, t117, res);
							live = live & !t110;
						}
						let t118 = t110 & live;
						if any(&t118) {
							let t119 = i83503d7384e369e9(l, lid0, t110, x5.as_mut_ptr() as *const u8, 0u32);
							let t120: R<8> = lo(t119);
							let t121 = x0 + splat64(51536u64);
							let t122 = x21 * splat64(4u64);
							let t123 = t121 + t122;
							sta_u32(t123, t110, t120);
						}
						let t124 = t110 & live;
						let t125 = x22;
						x22 = x22.wrapping_add(1u64);
						t110 = t110 & live;
					}
					if any(&live) {
						let t126 = x0 + splat64(8u64);
						let t127 = splat64(3u64);
						sta_u64(t126, live, t127);
						let t128 = x0 + splat64(16u64);
						let t129 = splat64(18446744073709551615u64);
						sta_u64(t128, live, t129);
					}
				} else {
					let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t130, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t131 = ix_on(live, t1);
		let t132 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t131, 24);
		let t133 = ix_on(live, t1);
		let t134 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t133, 24);
		let t135 = ceq_r(t134, x3);
		let t136 = tst_r(t132, t132);
		let t137 = t136 & t135;
		res = bsl_r(live, t137, res);
		return res;
	}
	res
}

/// `runs_len`.
pub(super) unsafe fn i112ab5d1cad8a56e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let [mut x1, mut x2] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i113ad64cc8cfd91c(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i7a3a4b67293210a7(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i9f4b759c72a7bdff(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i113c7bc341762bfa(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = x3 * t0;
	let t2 = i1f08edbabc1272e0(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = i564707fa4b421b4f(l, lid0, live, t5, t6);
	let t7 = i1f08edbabc1272e0(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `own_row`.
pub(super) unsafe fn i11aa185417c9843d(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>) -> R<8> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z8; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z16; 4];
	let mut live = k;
	let mut res = Z8;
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
		let t12 = Z8;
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
				let t20 = i1942302c377abcf3(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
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
			let t32 = splat(112u32);
			let t33 = iffbd4ad78b670a46(l, lid0, live, t31, t32, 8u32);
			let t34: R<8> = lo(t33);
			x4 = t29 + cat_w(t34, Z8);
			let t35 = addrs_w(x4, live);
			let t36 = x4 + splat64(0u64);
			let t37: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
			let t38 = x4 + splat64(4u64);
			let t39: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(4u64 as u64 as usize));
			let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
			let t41 = cne_r(t40, t12);
			let t42 = live & t41;
			if any(&t42) {
				let t43 = x4 + splat64(8u64);
				let t44: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t44[j] as *const u8) as *const u8);
				x7 = i235fa5ae86875cdc(l, lid0, t42, x0b, x0i, x2, x6);
				let t45 = ix_on(t42, t0);
				x8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t45, 64);
				let t46 = ix_on(t42, t0);
				x9 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t46, 64);
				let mut t47 = t42;
				loop {
					let t48 = clt_r(x8, x9);
					t47 = t47 & t48;
					if !any(&t47) { break; }
					let t49 = x8 + x9;
					x10 = R(core::array::from_fn(|r| vshlq_u32(t49[r], vdupq_n_s32(-1))));
					let t50 = i00526e397d2d571a(l, lid0, t47, x1b, x1i, x10, x6);
					let t51 = lt64s(t50, x7);
					let t52 = t47 & t51;
					{
						let t53 = splat(1u32);
						let t54 = x10 + t53;
						x8 = bsl_r(t52, t54, x8);
					}
					let t55 = t47 & !t51;
					{
						x9 = bsl_r(t55, x10, x9);
					}
				}
				let mut t56 = t42;
				loop {
					let t57 = ix_on(t56, t0);
					let t58 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t57, 64);
					let t59 = clt_r(x8, t58);
					let t60 = t56 & t59;
					let mut t61: R<8> = t59;
					if any(&t60) {
						let t62 = i00526e397d2d571a(l, lid0, t60, x1b, x1i, x8, x6);
						let t63 = eq64(t62, x7);
						t61 = bsl_r(t60, t63, t61);
					}
					t56 = t56 & t61;
					if !any(&t56) { break; }
					let t64 = i1942302c377abcf3(l, lid0, t56, x0b, x0i, x1b, x1i, x8, x2);
					let t65 = t56 & t64;
					{
						res = bsl_r(t65, x8, res);
						live = live & !t65;
					}
					let t66 = t56 & live;
					let t67 = splat(1u32);
					let t68 = x8 + t67;
					let t69 = x8;
					x8 = t68;
					t56 = t56 & live;
				}
				let t70 = t42 & live;
				if any(&t70) {
					let t71 = splat(4294967295u32);
					res = bsl_r(t70, t71, res);
					live = live & !t70;
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t72 = live;
				loop {
					let t73 = splat(x12);
					let t74 = clt_r(t73, x5);
					t72 = t72 & t74;
					if !any(&t72) { break; }
					let t75 = ix_on(t72, t0);
					let t76 = ld_u64(x1b as *const u8, t75, 64);
					let t77 = x4 + splat64(8u64);
					let t78: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(8u64 as u64 as usize));
					let t79 = t77 + splat64(2u32.wrapping_mul(x12) as u64);
					let t80: [usize; 32] = core::array::from_fn(|j| t78[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t81 = ldj_u16(|j| (t80[j] as *const u8) as *const u8);
					let t82 = i235fa5ae86875cdc(l, lid0, t72, x0b, x0i, x2, t81);
					let t83 = i693936ebc1b6e442(l, lid0, t72, t76, 0u64, x11, t82);
					x11 = bsl_w(t72, t83, x11);
					let t84 = t72 & live;
					let t85 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t86 = ix_on(live, t0);
				let t87 = ld_u64(x1b as *const u8, t86, 64);
				x13 = i89334942ed23c3a8(l, lid0, live, t87, 0u64, t12, x11);
				x14 = 0u32;
				let mut t88 = live;
				loop {
					let t89: R<8> = lo(x13);
					let t90 = splat(x14);
					let t91 = clt_r(t90, t89);
					t88 = t88 & t91;
					if !any(&t88) { break; }
					let t92 = ix_on(t88, t0);
					let t93 = ld_u64(x1b as *const u8, t92, 64);
					let t94 = shr64(x13, 32u64 as u32);
					let t95: R<8> = lo(t94);
					let t96 = splat(x14);
					let t97 = t95 + t96;
					x15 = ib97f38fcfe0ec8a0(l, lid0, t88, t93, 0u64, t12, t97);
					let t98 = i1942302c377abcf3(l, lid0, t88, x0b, x0i, x1b, x1i, x15, x2);
					let t99 = t88 & t98;
					{
						res = bsl_r(t99, x15, res);
						live = live & !t99;
					}
					let t100 = t88 & live;
					let t101 = x14;
					x14 = x14.wrapping_add(1u32);
					t88 = t88 & live;
				}
				if any(&live) {
					let t102 = splat(4294967295u32);
					res = bsl_r(live, t102, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `probe_of`.
pub(super) unsafe fn i11adeac4ce794e32(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: u32, x3: R<16>) -> [[u8; 112]; 32] {
	let mut x4 = [[0u8; 112]; 32];
	let mut live = k;
	let mut res: [[u8; 112]; 32] = [[0u8; 112]; 32];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 112));
	let t3 = splat(x1);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t4[j] as usize * 112));
	let t5 = splat(4294967295u32);
	let t6 = words8(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t6[j] as usize * 112));
	let t7 = splat(x1);
	let t8 = words8(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = splat(x2);
	let t10 = words8(t1);
	stj_u32(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t10[j] as usize * 112));
	let t11 = words8(t1);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = splat(2u32);
	let t13 = words8(t1);
	stj_u32(live, t12, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t13[j] as usize * 112));
	let t14 = words8(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t14[j] as usize * 112));
	let t15 = Z8;
	let t16 = words8(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t16[j] as usize * 112));
	let t17 = words8(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t17[j] as usize * 112));
	for j in 0..32 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i11fe9d432f1e9877(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<16> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let [mut x1, mut x2] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = Z8;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ic7d79bdea2f1b107(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<8> = lo(t15);
			let t20: R<8> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z8), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27 = id26a7ef4e4c5e229(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = t10 & live;
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = x6 - t28;
		}
	}
	let t31: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t32 = cne_r(t31, t3);
	let t33 = live & t32;
	{
		let t34 = id26a7ef4e4c5e229(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), Z8);
	res = id26a7ef4e4c5e229(l, lid0, live, x1, t35);
	return res;
}

/// `side_a`.
pub(super) unsafe fn i1342fd8d5b74d6d7(l: &Launch, lid0: u32, k: R<8>, arg2: *const u8) -> [u8; 8] {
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

/// `src_get`.
pub(super) unsafe fn i1354f93001c4d358(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z8; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i3030b5bb4997407d(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t8 = i296d6b0bc70df6d9(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = Z16;
		let t10 = live & x4;
		let t11 = live & !x4;
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 40);
			let t16 = i0ab755b231253cb0(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = icfcc48fd3f9f5ed6(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = live & !live;
	}
	res
}

/// `delta_wide`.
#[inline]
pub(super) unsafe fn i138283625c5ea9fe(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg5.wrapping_add((a0.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

