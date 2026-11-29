//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_pscan`.
pub(super) unsafe fn ib7ba181c6b3f6e39(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: R<16>, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [Z8; 5];
	let mut live = splat(u32::MAX);
	x6 = i52a33c8f4bf24118(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = Z8;
	x7 = t0;
	x8 = 0u32;
	loop {
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !any(&t2) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = Z8;
		let t6 = !t4;
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t10, 64);
			let t12: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t13 = t11 + t12;
			let t14: R<8> = lo(t13);
			let t15 = t9 + cat_w(t14, Z8);
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = t19 & t20;
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
				let t27 = x7 + x11_0;
				let t28 = splat(4u32);
				let t29 = t28 * t27;
				let t30 = t26 + t29;
				let t31: R<8> = lo(t30);
				let t32 = t24 + cat_w(t31, Z8);
				sta_u32(t32, t21, t3);
			}
			let t33 = x7 + x11_0;
			let t34 = t33 + x10;
			let t35 = splat(1u32);
			let t36 = t34 - t35;
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 64);
			let t42: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t43 = t41 + t42;
			let t44: R<8> = lo(t43);
			let t45 = t39 + cat_w(t44, Z8);
			sta_u32(t45, t19, t36);
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = live & t47;
		{
			live = live & !t48;
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = t54 * x7;
			let t56 = t53 + t55;
			let t57: R<8> = lo(t56);
			let t58 = t51 + cat_w(t57, Z8);
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = t60 + splat64(20u64);
			sta_u32(t61, live, x7);
			let t62 = ia7b2768d9569428b(l, lid0, live, x1);
			let t63 = ie56a721805a039a4(l, lid0, live, x1, arg5, 1u32, t62, x7);
		}
	}
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn ib831eafee33f462d(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = id82e3f7ba45cd0d0(l, lid0, live, t0, t1);
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn ib8fa665a5a6f0b4e(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `clif_rel_group_row`.
pub(super) unsafe fn ib97f38fcfe0ec8a0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64, x2: R<8>, x3: R<8>) -> R<8> {
	let mut x4: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x16, mut x25] = [Z8; 5];
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z16; 14];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = 0u64;
	let t0 = Z8;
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
	x13 = cat_w(lo(x5), Z8);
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
	x22 = cat_w(lo(x6), Z8);
	x23 = x22 * splat64(4u64);
	x24 = x21 + x23;
	let t4 = x0 + x24;
	x25 = lda_u32(t4, live);
	res = x25;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn ib99ecb12005b4e39(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<16>) -> R<8> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = iffcfced099be1765(l, lid0, live, x0);
	let t0 = Z8;
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ia0a69ccfe68ba14e(l, lid0, live, x0);
		let t4 = i04d2db66c61016a2(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = x4 - t5;
		x6 = t4 & t6;
		let mut t7 = live;
		loop {
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = t7 & t8;
			if !any(&t7) { break; }
			let t9 = splat(4u32);
			let t10 = t9 * x6;
			let t11 = x5 + t10;
			let t12: R<8> = lo(t11);
			let t13 = x0 + cat_w(t12, Z8);
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = t7 & t14;
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			let t17 = t7 & live;
			if any(&t17) {
				let t18 = iaf2b7f756e0eeed2(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = t17 & t18;
				{
					res = bsl_r(t19, x7, res);
					live = live & !t19;
				}
			}
			let t20 = t7 & live;
			let t21 = x6 + t5;
			let t22 = x4 - t5;
			x6 = t21 & t22;
			t7 = t7 & live;
		}
	}
	res
}

/// `merge_sketch_items_inner`.
pub(super) unsafe fn ib9cafc569f030203(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ib057e0f51055c6c6(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
pub(super) unsafe fn ib9f2db02ee6f2c9d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = iec0b331edfd3cca9(l, lid0, live, x0, x1, x2);
	res = iad48fcfe16132e61(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ibacd5b0834692742(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(56u64);
	let t1 = lda_u64(t0, live);
	i4020ca69da67609f(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i9f4b759c72a7bdff(l, lid0, live, t2, x1, x2);
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn ibb399f5c8f3860c7(l: &Launch, lid0: u32, k: R<8>, arg5_x0: *const u8, x1: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<8> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn ibbfa19cb002ff696(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = ida431089d35d8f60(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_rows_len`.
pub(super) unsafe fn ibbff54ff115a0baf(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64) -> R<8> {
	let mut x2: u64 = 0;
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = x0 + splat64(x2);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn ibc4ea69756599bae(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_pscan_items_n`.
pub(super) unsafe fn ibd318c5885695941(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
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
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i3a9ca5f6474f16e3(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `room_of_room_of_items_inner`.
pub(super) unsafe fn ibe200b516716b7fa(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i22a9d386a3248188(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_parent_step`.
pub(super) unsafe fn ibebb79811c91325a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let [mut x3, mut x5, mut x6] = [Z8; 3];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0 = Z8;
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
		x4 = i6ae3be6a423bb829(l, lid0, live, x0, x1, x3);
		let t5 = lo(x4) & t4;
		let t6 = eq64(cat_w(t5, Z8), splat64(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w(lo(x3), Z8);
			res = bsl_w(t7, t8, res);
			live = live & !t7;
		}
		if any(&live) {
			let t9 = shr64(x4, 2u64 as u32);
			x5 = lo(t9);
			let t10 = x5 - t4;
			let t11 = cge_r(t10, x2);
			let t12 = live & t11;
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = live & !t12;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t14 = splat(2u32);
				let t15 = lo(x4) & t14;
				let t16 = ne64(cat_w(t15, Z8), splat64(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w(lo(x6), Z8);
					res = bsl_w(t17, t18, res);
					live = live & !t17;
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = live & t19;
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = live & !t20;
					}
					if any(&live) {
						let t22: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t23 = splat(t22 as u32);
						let t24 = splat((t22 >> 32) as u32);
						let t25 = t23 | x6;
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `ukl_tg_barrier_device`.
#[inline]
pub(super) unsafe fn ibee3cd598e607d4b(l: &Launch, lid0: u32, k: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn ibf86d0504314e3c6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ie5dee252c92ce003(l, lid0, live, x0, x1);
	let t1 = splat(x2);
	res = i15206524237ec63b(l, lid0, live, t0, t1);
	return res;
}

/// `merge_passes_again_inner`.
pub(super) unsafe fn ic12b2c41945ffffb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x10 = i0ce59cbd39efebcb(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
								let t28 = if92cded19cb8c3f2(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = if92cded19cb8c3f2(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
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

/// `merge_place_items_n`.
pub(super) unsafe fn ic206532513ab0535(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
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
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i3a9ca5f6474f16e3(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `cache_col`.
pub(super) unsafe fn ic2937619303d0943(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	let t2 = t1 + splat64(8u64);
	let t3 = t2 + splat64(2u32.wrapping_mul(x2) as u64);
	res = lda_u16(t3, live);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn ic3475f98e8ec8a03(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: u32, x3: R<16>) {
	let mut x4 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z8;
	let t4 = cne_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<8> = lo(t7);
		let t9 = x4 + cat_w(t8, Z8);
		let t10 = x0 + t9;
		sta_u64(t10, t5, x3);
	}
	let t11 = live & !t4;
	{
		let t12: R<8> = lo(x3);
		let t13 = splat(4u32);
		let t14 = t13 * x1;
		let t15: R<8> = lo(t14);
		let t16 = x4 + cat_w(t15, Z8);
		let t17 = x0 + t16;
		sta_u32(t17, t11, t12);
	}
}

/// `atom_is`.
pub(super) unsafe fn ic3994835ec5175d1(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2b: *const u8, x2i: u32) -> R<8> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z8; 3];
	let [mut x3, mut x4, mut x5] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 88u32, 1u32);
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
				let t12 = idb7d0d1b3e2b3bad(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = ib52cbb4a81ccb343(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = ib52cbb4a81ccb343(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = ia50c3f816e6aca9e(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z8;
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
			let t32: R<8> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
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
		let t43 = Z8;
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = t44 & t45;
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ic420e9494cae204d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z8; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z16; 6];
	let mut live = k;
	let mut res = Z8;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = i6bdc79a8fd69021b(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z8;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<8> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i22b455d85a3bd4a2(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<8> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i113c7bc341762bfa(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i4d44ce1c9aa06ea5(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<8> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z8) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<8> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = i01df079cbbde449d(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<8> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_ranks_items_n`.
pub(super) unsafe fn ic42f13d8aca9f609(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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

/// `layer_kills_n`.
pub(super) unsafe fn ic464e8e9a76a3c88(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 64);
	let t3 = i5c582d5f67deb08d(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 64);
	let t6 = if47e88e206054137(l, lid0, live, t5);
	res = t3 - t6;
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn ic48c7e3fafdc96e4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i15206524237ec63b(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z8;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i18264efa02b95c6b(l, lid0, t4, t5, t11);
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

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn ic6fd7be9a53b14da(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z8; 13];
	let [mut x16, mut x17] = [Z16; 2];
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
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x18 = x15_0 as u32;
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	x22 = i866cfd77ea063483(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..32 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t22 = iota(0u32);
		let t23 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 12));
		let t24 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t24[j] as usize * 12));
		let t25 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 12));
		x25 = t0;
		let t26 = iota(x23);
		let t27 = splat(x22);
		let t28 = clt_r(t26, t27);
		let mut t29: R<8> = t28;
		if any(&t28) {
			let t30 = splat64(arg0 as usize as u64);
			let t31 = splat(x18);
			let t32 = ided964054830ca5e(l, lid0, t28, t30, t31, t26);
			t29 = bsl_r(t28, t32, t29);
		}
		x26 = t29;
		if any(&x26) {
			let mut t33 = [0u8; 40];
			(t33.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t33.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t33.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t33.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t33.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t33.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t33.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t33.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t33.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t34 = i9be33b13c39a65b2(l, lid0, x26, arg0, t33.as_ptr(), t26, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = bsl_r(x26, t34, x25);
		}
		let t35 = splat(1u32);
		let t36 = x25 & t35;
		let t37: R<8> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t38 = t37 & t35;
		let t39 = t36 + t38;
		let t40: R<8> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
		let t41 = t40 & t35;
		x27 = t39 + t41;
		let t42 = splat(3u32);
		let t43 = x25 & t42;
		let t44 = cne_r(t43, t42);
		x28 = x26 & t44;
		let t45 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t22, 8);
		x29_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		let mut t46 = Z8;
		let t47 = !x28;
		{
			t46 = bsl_r(x28, t35, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t48 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x30_0 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t22, 8);
		x30_4 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			if !(x31 < 3u32) { break; }
			let t49: R<8> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))));
			let t50 = t49 & t35;
			let t51 = cne_r(t50, t0);
			if any(&t51) {
				let t52 = x19 + x29_0;
				let t53 = x32;
				x32 = x32 - t51;
				let t54 = t52 + t53;
				let t55 = ix_on(t51, t22);
				let t56 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t55, 12);
				let t57 = cat_w(lo(t56), Z8);
				id4c2b826c05cae72(l, lid0, t51, x16, t54, t57);
			}
			let t58 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t59 = x20 + x30_0;
			let t60 = splat64(arg0 as usize as u64);
			let t61 = splat(x18);
			let t62 = splat(x15_20);
			let t63 = i82fa59c1fe1c74d2(l, lid0, x28, t60, t61, t26, t62);
			id4c2b826c05cae72(l, lid0, x28, x17, t59, t63);
		}
		x19 = x19 + x29_4;
		x20 = x20 + x30_4;
		x21 = x21.wrapping_add(x10);
	}
	ibee3cd598e607d4b(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t64 = iota(x9);
		let t65 = cne_r(t64, t0);
		let t66 = live & t65;
		{
			live = live & !t66;
		}
		if any(&live) {
			let t67 = i912705c792128080(l, lid0, live, x16, x19);
			let t68 = i912705c792128080(l, lid0, live, x17, x20);
		}
	}
}

/// `text_next`.
pub(super) unsafe fn ic7d79bdea2f1b107(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>, x2: &mut R<8>) -> R<8> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z8;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t11: R<8> = lo(t8);
		let t12 = t7 + cat_w(t11, Z8);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z8;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z8;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z8;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t49: R<8> = lo(t47);
				let t50 = t46 + cat_w(t49, Z8);
				let t51 = lda_u8(t50, t38);
				let t52: R<8> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = i55193ebbd98c819e(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t65: R<8> = lo(t63);
				let t66 = t62 + cat_w(t65, Z8);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i55193ebbd98c819e(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = i55193ebbd98c819e(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i55193ebbd98c819e(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i55193ebbd98c819e(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i55193ebbd98c819e(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ifecdce525be43ee6(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z8;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i55193ebbd98c819e(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
						let t101 = i55193ebbd98c819e(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `square_map_inner`.
pub(super) unsafe fn ic827d86ab89d3544(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [Z16; 4];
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
		let t10 = splat64(arg0 as usize as u64);
		let t11 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = id82e3f7ba45cd0d0(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = id82e3f7ba45cd0d0(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = x10 + splat64(328u64);
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = splat64(8u64) * x12;
		let t19 = splat64(16u64) + t18;
		let t20 = x11 + splat64(320u64);
		let t21: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(320u64 as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = x11 + splat64(328u64);
		let t23: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(328u64 as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = x10 + splat64(336u64);
		let t25: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t26: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t27: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t28 = cat_w(t26, t27);
		let t29 = t24 + t28;
		x13 = lda_u64(t29, live);
		let t30 = x13 * x13;
		let t31 = t30 * x13;
		let t32 = x11 + splat64(336u64);
		let t33: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(336u64 as u64 as usize));
		let t34: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t35: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t36 = cat_w(t34, t35);
		let t37 = t32 + t36;
		sta_u64(t37, live, t31);
	}
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn ic897c7a5fedf91fe(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i76d26fff77c279d6(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn ic9502c097049cc8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i4e1fc2806724679f(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `cache_hash`.
pub(super) unsafe fn ic9ddc0b6c1855667(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>, x2: R<16>) -> R<8> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = x2 + splat64((x4 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, live);
		let t5: R<8> = lo(t4);
		let t6 = shl64(cat_w(t5, Z8), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t6;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t8: R<8> = lo(x1);
	let t9 = shl64(cat_w(t8, Z8), 40u64 as u32);
	let t10: R<8> = lo(x0);
	let t11 = cat_w(t10, Z8) ^ t9;
	x5 = t11 * splat64(11400714819323198485u64);
	let t12 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t12;
	let t13 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t13;
	let t14 = shr64(x5, 32u64 as u32);
	res = lo(t14);
	return res;
}

/// `state_first`.
pub(super) unsafe fn icae88bbb04de36cd(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: u32, x3: R<16>) -> R<8> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i11adeac4ce794e32(l, lid0, live, arg0, x1, x2, x3);
	let t1 = iota(0u32);
	let t2: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w(lo(t5), hi(t5));
	res = i8d9a87fda95932f7(l, lid0, live, t6);
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn icb5113acbb740fce(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_end_few`.
pub(super) unsafe fn icb8a892a71324a9e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut x3 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	x6 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		let t2 = splat(x7);
		let t3 = clt_r(t2, x4);
		let t4 = t3 & live;
		if !any(&t4) { break; }
		let t5 = x0 + splat64(1360u64);
		let t6 = t5 + splat64((x7 as u64).wrapping_mul(16u64));
		let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
		let t8 = lda_u64(t7, live);
		let t9 = ge64s(t8, x3);
		let t10 = x5 & t9;
		let t11 = x0 + splat64(1360u64);
		let t12 = t11 + splat64((x7 as u64).wrapping_mul(16u64));
		let t13 = t12 + splat64(0u64.wrapping_mul(8u64));
		let t14 = lda_u64(t13, live);
		let t15 = t14 - x3;
		let t16 = lt64s(t15, splat64(4096i64 as u64));
		x5 = t10 & t16;
		let t17 = live & x6;
		let mut t18: R<8> = x6;
		if any(&t17) {
			let t19 = x0 + splat64(1360u64);
			let t20 = t19 + splat64((x7 as u64).wrapping_mul(16u64));
			let t21 = t20 + splat64(0u64.wrapping_mul(8u64));
			let t22 = lda_u64(t21, t17);
			let t23 = i49c910f5b3ad1f9e(l, lid0, t17, t22);
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t24 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t25 = x5 & live;
	if any(&t25) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			let t26 = x0 + splat64(2384u64);
			let t27 = t26 + splat64((x8 as u64).wrapping_mul(4u64));
			let t28 = Z8;
			sta_u32(t27, live, t28);
			let t29 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t30 = x0 + splat64(24u64);
		sta_u64(t30, live, x3);
		let t31 = x0 + splat64(32u64);
		let t32 = splat64(0u64);
		sta_u64(t31, live, t32);
		let t33 = x0 + splat64(40u64);
		sta_u64(t33, live, t32);
		x9 = 0u32;
		loop {
			let t34 = splat(x9);
			let t35 = clt_r(t34, x4);
			let t36 = t35 & live;
			if !any(&t36) { break; }
			let t37 = x0 + splat64(32u64);
			let t38 = lda_u64(t37, live);
			let t39 = x0 + splat64(1360u64);
			let t40 = t39 + splat64((x9 as u64).wrapping_mul(16u64));
			let t41 = t40 + splat64(1u64.wrapping_mul(8u64));
			let t42 = lda_u64(t41, live);
			let t43 = lt64s(splat64(0i64 as u64), t42);
			let mut t44 = Z8;
			let t45 = live & t43;
			let t46 = live & !t43;
			{
				let t47 = splat(1u32);
				t44 = bsl_r(t45, t47, t44);
			}
			{
				let t48 = Z8;
				t44 = bsl_r(t46, t48, t44);
			}
			let t49: R<8> = lo(t44);
			let t50 = t38 + cat_w(t49, Z8);
			sta_u64(t37, live, t50);
			let t51 = x0 + splat64(1360u64);
			let t52 = t51 + splat64((x9 as u64).wrapping_mul(16u64));
			let t53 = t52 + splat64(1u64.wrapping_mul(8u64));
			let t54 = lda_u64(t53, live);
			let t55: R<8> = lo(t54);
			let t56 = x0 + splat64(2384u64);
			let t57 = x0 + splat64(1360u64);
			let t58 = t57 + splat64((x9 as u64).wrapping_mul(16u64));
			let t59 = t58 + splat64(0u64.wrapping_mul(8u64));
			let t60 = lda_u64(t59, live);
			let t61 = t60 - x3;
			let t62: R<8> = lo(t61);
			let t63: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t62[r])));
			let t64: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t62[r])));
			let t65 = cat_w(t63, t64);
			let t66 = t56 + t65;
			sta_u32(t66, live, t55);
			let t67 = x0 + splat64(40u64);
			let t68 = lda_u64(t67, live);
			let t69 = x0 + splat64(1360u64);
			let t70 = t69 + splat64((x9 as u64).wrapping_mul(16u64));
			let t71 = t70 + splat64(1u64.wrapping_mul(8u64));
			let t72 = lda_u64(t71, live);
			let t73 = x0 + splat64(1360u64);
			let t74 = t73 + splat64((x9 as u64).wrapping_mul(16u64));
			let t75 = t74 + splat64(1u64.wrapping_mul(8u64));
			let t76 = lda_u64(t75, live);
			let t77 = t72 * t76;
			let t78 = t68 + t77;
			sta_u64(t67, live, t78);
			let t79 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t80 = i24eb667f32a55013(l, lid0, live, x0, x1, x2);
		let t81 = x0 + splat64(8u64);
		let t82 = splat64(1u64);
		sta_u64(t81, live, t82);
		let t83 = x0 + splat64(16u64);
		let t84 = splat64(18446744073709551615u64);
		sta_u64(t83, live, t84);
	} else {
		let t85 = x6 & live;
		if any(&t85) {
			i03b0e80c1ba447e1(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				let t86 = splat(x10);
				let t87 = clt_r(t86, x4);
				let t88 = t87 & live;
				if !any(&t88) { break; }
				let t89 = x0 + splat64(1360u64);
				let t90 = t89 + splat64((x10 as u64).wrapping_mul(16u64));
				let t91 = t90 + splat64(0u64.wrapping_mul(8u64));
				let t92 = lda_u64(t91, live);
				let t93 = x0 + splat64(1360u64);
				let t94 = t93 + splat64((x10 as u64).wrapping_mul(16u64));
				let t95 = t94 + splat64(1u64.wrapping_mul(8u64));
				let t96 = lda_u64(t95, live);
				i76d9df8845de5692(l, lid0, live, x0, t92, t96);
				let t97 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t98 = iea88410a21df8653(l, lid0, live, x0, x1, x2);
		} else {
			i0413707e344e4ec6(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				let t99 = splat(x11);
				let t100 = clt_r(t99, x4);
				let t101 = t100 & live;
				if !any(&t101) { break; }
				let t102 = x0 + splat64(1360u64);
				let t103 = t102 + splat64((x11 as u64).wrapping_mul(16u64));
				let t104 = t103 + splat64(0u64.wrapping_mul(8u64));
				let t105 = lda_u64(t104, live);
				let t106 = x0 + splat64(1360u64);
				let t107 = t106 + splat64((x11 as u64).wrapping_mul(16u64));
				let t108 = t107 + splat64(1u64.wrapping_mul(8u64));
				let t109 = lda_u64(t108, live);
				i8e891b5dd652c2e4(l, lid0, live, x0, t105, t109);
				let t110 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t111 = splat64(x2);
			i8e891b5dd652c2e4(l, lid0, live, x0, x1, t111);
			id9d1d6a7dbdbe4aa(l, lid0, live, x0);
		}
	}
}

/// `work_of`.
pub(super) unsafe fn icbb0833934d4103a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 64]; 32] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [Z8; 14];
	let mut x2_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = ie4f5d4d282b5e53d(l, lid0, live, t0);
	let t2: R<8> = lo(t1);
	x2_0 = x0 + cat_w(t2, Z8);
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x2_12 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = t8 * x1;
	let t10 = x3 + t9;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = t8 * x1;
	let t12 = x3 + t11;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = t8 * x1;
	let t14 = x3 + t13;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = x2_12 + t6;
	let t16 = t8 * t15;
	let t17 = x3 + t16;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = x2_12 + t6;
	let t19 = t8 * t18;
	let t20 = x3 + t19;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = t8 * x1;
	let t22 = x3 + t21;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = t8 * x1;
	let t24 = x3 + t23;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = t8 * x1;
	let t26 = x3 + t25;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = x1 + t6;
	let t28 = t8 * t27;
	let t29 = x3 + t28;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = t8 * x1;
	let t31 = x3 + t30;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 32];
	let t33 = words16(x2_0);
	let t34 = words8(x2_8);
	let t35 = words8(x2_12);
	let t36 = words8(x2_16);
	let t37 = words8(x2_20);
	let t38 = words8(x2_24);
	let t39 = words8(x2_28);
	let t40 = words8(x2_32);
	let t41 = words8(x2_36);
	let t42 = words8(x2_40);
	let t43 = words8(x2_44);
	let t44 = words8(x2_48);
	let t45 = words8(x2_52);
	let t46 = words8(x2_56);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t33[32 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn icc0bded01d26610c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	let t4 = lda_u32(t3, live);
	let t5 = Z8;
	let t6 = cne_r(t4, t5);
	let mut t7 = Z8;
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

/// `cache_commit_commit_items_inner`.
pub(super) unsafe fn icc8a66a2b33e13e9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i39bca867ad0e1653(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rr_entry`.
pub(super) unsafe fn icc9fc987fb923bdd(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i7c6f1d0f90e15d80(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<8> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z8);
	res = lda_u32(t7, live);
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn icd6e635f34d0715f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i6b6a5ac38f437ec8(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `names_of`.
pub(super) unsafe fn icdc91f0bf223c44b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = Z8;
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = ia06d7e7037d79df0(l, lid0, live, x0, x1);
	let t0 = i7d3a71430473f38c(l, lid0, live, x0, x1);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = live & !t12;
	let mut t14: R<8> = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = t13 & t16;
		let mut t18: R<8> = t16;
		if any(&t17) {
			let t19 = i56c6989295ba56ba(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	let t21 = words8(t8);
	stj_u8(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = if668ac1f789198df(l, lid0, live, x0, x1, (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
	let t23: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r])));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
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

/// `text_hex`.
pub(super) unsafe fn icf91308ea8f8bc07(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, mut x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<8> = lo(x1);
	let t2 = x0 + cat_w(t1, Z8);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = live & t6;
	{
		let t8 = x1;
		x1 = x1 - t7;
	}
	let t9 = ceq_r(x1, x2);
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13 = clt_r(x1, x2);
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<8> = lo(x1);
			let t15 = x0 + cat_w(t14, Z8);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = x4 - t16;
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = Z8;
			let t21 = t12 & t19;
			let t22 = t12 & !t19;
			{
				let t23 = x4 - t16;
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = x4 | t24;
				let t26 = splat(97u32);
				let t27 = t25 - t26;
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = Z8;
				let t31 = t22 & t29;
				let t32 = t22 & !t29;
				{
					let t33 = x4 | t24;
					let t34 = t33 - t26;
					let t35 = t34 + t18;
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = t12 & t38;
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = live & !t39;
			}
			let t41 = t12 & live;
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<8> = lo(x5);
				let t44 = t42 + cat_w(t43, Z8);
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = t41 & t45;
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = live & !t46;
				}
			}
			let t48 = t12 & live;
			let t49 = splat(1u32);
			let t50 = x1 + t49;
			let t51 = x1;
			x1 = t50;
			t12 = t12 & live;
		}
		if any(&live) {
			let t52: R<8> = lo(x3);
			res = bsl_r(live, t52, res);
			live = live & !live;
		}
	}
	res
}

/// `shape_ix_key`.
pub(super) unsafe fn icfac54e6bd717de4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32, x2: R<16>) -> R<8> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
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

/// `own_live`.
pub(super) unsafe fn icfac5fb0bc5fdcdb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<16>, x4: R<8>) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6 = Z8;
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x5 = i44dfbb3591b513b3(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i3ab814a9fa019e6a(l, lid0, t0, x0, x6);
		let t3 = i87e4067ee85f88ea(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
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

/// `layer_get`.
pub(super) unsafe fn icfcc48fd3f9f5ed6(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i933f3ac571183a37(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i9f4b759c72a7bdff(l, lid0, live, t4, x1, x2);
	return res;
}

/// `text_len`.
pub(super) unsafe fn id00182bdb0f1b000(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z8;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = ia50c3f816e6aca9e(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `room_add`.
pub(super) unsafe fn id11dcf12b57bb2bd(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: &mut [R<16>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i36844aa0e66f1b26(l, lid0, live, x0, x1);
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
		let t5: R<8> = lo(t4);
		let t6 = x0 + cat_w(t5, Z8);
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
			let t17: R<8> = lo(t16);
			let t18 = x0 + cat_w(t17, Z8);
			let t19 = lda_u32(t18, t7);
			let t20: R<8> = lo(t19);
			let t21 = (*x2)[t12] + cat_w(t20, Z8);
			(*x2)[t12] = bsl_w(t7, t21, (*x2)[t12]);
			let t22 = t7 & live;
			let t23 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `atom_is`.
pub(super) unsafe fn id1ba0de4a2ec162a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2b: *const u8, x2i: u32) -> R<8> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z8; 3];
	let [mut x3, mut x4, mut x5] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 88u32, 1u32);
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
				let t12 = idb7d0d1b3e2b3bad(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = ib52cbb4a81ccb343(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = ib52cbb4a81ccb343(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		let t16 = ic7d79bdea2f1b107(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z8;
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
			let t32: R<8> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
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
		let t43 = Z8;
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = t44 & t45;
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `xctx`.
pub(super) unsafe fn id1f5f874e7209430(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 32] {
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12, mut x2_16] = [Z8; 3];
	let mut x2_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x2_0 = ld_u64(x0b as *const u8, t1, 40);
	let t2 = addrs_w(x2_0, live);
	let t3 = ix_on(live, t0);
	x2_8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t3, 40);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	x2_12 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let t6 = ix_on(live, t4);
	let t7 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = splat(1u32);
	x2_16 = t7 - t8;
	let mut t9 = [[0u8; 24]; 32];
	let t10 = words16(x2_0);
	let t11 = words8(x2_8);
	let t12 = words8(x2_12);
	let t13 = words8(x2_16);
	for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t10[32 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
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

/// `rr_next`.
pub(super) unsafe fn id33a55ee11405020(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	x3 = ib9f2db02ee6f2c9d(l, lid0, live, t1, t2, x2);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	let t5 = x0 + splat64(32u64);
	let t6 = ib9f2db02ee6f2c9d(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = Z8;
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

/// `rel_create`.
pub(super) unsafe fn id3d2dcdc36cc2ae6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<8>, x5: R<8>, x6: R<8>) -> R<8> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	x8 = i2eae0f7f2024913d(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = t10 & live;
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = x8 + t12;
			let t14: R<8> = lo(t13);
			let t15 = x0 + cat_w(t14, Z8);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z8;
		let t18 = x8 + t17;
		let t19: R<8> = lo(t18);
		let t20 = x0 + cat_w(t19, Z8);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<8> = lo(t22);
		let t24 = x0 + cat_w(t23, Z8);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z8;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<8> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<8> = lo(x8);
		let t31 = x0 + cat_w(t30, Z8);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z8;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = x8 + t37;
		let t39: R<8> = lo(t38);
		let t40 = x0 + cat_w(t39, Z8);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44 = i956762284a1247a8(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(t45[r])));
		let t47: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(t45[r])));
		let t48 = cat_w(t46, t47);
		let t49 = splat64(x3b as usize as u64) + t48;
		let t50 = cat_w(lo(t49), hi(t49));
		i31f7ecf9f658f00d(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = x8 + t51;
		let t53 = x8 + t4;
		let t54 = x4 * t2;
		let t55 = t53 + t54;
		i02e087f98f40882c(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `ix_less`.
pub(super) unsafe fn id3da9da3a9ff49e7(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 24);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))]);
	let t7 = cne_r(x3, x4);
	let t8 = live & t7;
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = splat(8u32);
		let t15 = t14 * x1;
		let t16 = t13 + t15;
		let t17: R<8> = lo(t16);
		let t18 = t11 + cat_w(t17, Z8);
		let t19 = lda_u64(t18, live);
		let t20: R<8> = lo(t19);
		let t21 = ix_on(live, t0);
		let t22 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t21, 24);
		x5 = t20 & t22;
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 24);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 24);
		let t27 = t14 * x2;
		let t28 = t26 + t27;
		let t29: R<8> = lo(t28);
		let t30 = t24 + cat_w(t29, Z8);
		let t31 = lda_u64(t30, live);
		let t32: R<8> = lo(t31);
		let t33 = ix_on(live, t0);
		let t34 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 24);
		x6 = t32 & t34;
		let t35 = cne_r(x5, x6);
		let t36 = live & t35;
		{
			let t37 = clt_r(x5, x6);
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = clt_r(x1, x2);
			res = bsl_r(live, t38, res);
			live = live & !live;
		}
	}
	res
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

/// `consolidate_sketch_inner`.
pub(super) unsafe fn id473299416c58f9d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	i626e310c68e8b527(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn id4c2b826c05cae72(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<16>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	sta_u64(t5, live, x2);
}

/// `atom_hash`.
pub(super) unsafe fn id561084fa03c8082(l: &Launch, lid0: u32, k: R<8>, x0: *const u8) -> R<16> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let [mut x1, mut x2] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z8;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = i03f4523147b2b9a4(l, lid0, t2, x0, &mut x3, &mut x4);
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
			let t11: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t15 = splat(8u32);
			let t16 = t15 * t14;
			let t17: R<8> = lo(t13);
			let t18: R<8> = lo(t16);
			let t19 = shlv64(cat_w(t17, Z8), t18);
			let t20 = x2 | t19;
			x2 = bsl_w(t8, t20, x2);
			let t21: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = t8 & t23;
			{
				let t25 = id26a7ef4e4c5e229(l, lid0, t24, x1, x2);
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t26 = t8 & live;
			let t27 = x7;
			x7 = x7.wrapping_add(1u32);
			let t28 = x6;
			x6 = x6 - t26;
		}
	}
	let t29: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t30 = cne_r(t29, t1);
	let t31 = live & t30;
	{
		let t32 = id26a7ef4e4c5e229(l, lid0, t31, x1, x2);
		x1 = bsl_w(t31, t32, x1);
	}
	let t33 = cat_w(lo(x6), Z8);
	res = id26a7ef4e4c5e229(l, lid0, live, x1, t33);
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

/// `text_byte`.
pub(super) unsafe fn id602fc4e95d9387c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(36u64);
	let t1 = lda_u32(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = lda_u32(t2, live);
	let t4 = ceq_r(t1, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = x0 + splat64(24u64);
		let t7 = x0 + splat64(28u64);
		let t8 = i9c25c0474db624c7(l, lid0, t5, x0, t6, t7);
		let t9 = x0 + splat64(32u64);
		sta_u32(t9, t5, t8);
		let t10 = x0 + splat64(36u64);
		let t11 = Z8;
		sta_u32(t10, t5, t11);
		let t12 = x0 + splat64(32u64);
		let t13 = lda_u32(t12, t5);
		let t14 = ceq_r(t13, t11);
		let t15 = t5 & t14;
		{
			let t16 = splat((-1i32) as u32);
			res = bsl_r(t15, t16, res);
			live = live & !t15;
		}
		let t17 = t5 & live;
		if any(&t17) {
			let t18 = x0 + splat64(32u64);
			let t19 = lda_u32(t18, t17);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(t19, t20);
			let t22 = t17 & t21;
			{
				let t23 = splat((-2i32) as u32);
				res = bsl_r(t22, t23, res);
				live = live & !t22;
			}
		}
	}
	if any(&live) {
		let t24 = x0 + splat64(28u64);
		let t25 = lda_u32(t24, live);
		let t26 = x0 + splat64(36u64);
		let t27 = lda_u32(t26, live);
		let t28 = t27;
		let t29 = splat(1u32);
		let t30 = t27 + t29;
		sta_u32(t26, live, t30);
		let t31 = splat(8u32);
		let t32 = t31 * t28;
		let t33: R<8> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t32[r], vdupq_n_u32(31)))))));
		let t34 = splat(255u32);
		let t35 = t33 & t34;
		res = bsl_r(live, t35, res);
		live = live & !live;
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

