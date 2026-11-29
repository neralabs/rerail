//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i3fc411b50277180c(l: &Launch, lid0: u32, x0: R<16>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z16; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		x9 = i740e1b99fa52302b(l, lid0, x7, x8);
		if ((x4) as u64 + 31) < ((x8) as u64) {
		} else if (((x4) as u64 + 31) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(31u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<8> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<8> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t12)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 32];
	let t18 = words16(x14_0);
	for j in 0..32 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[32 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `phase_freeze`.
pub(super) unsafe fn i400d96256180d047(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = icb5ef88dc7db2250(l, lid0, live, x1);
	let t1 = iota_n(x0i);
	let t2 = ix_on_n(live, t1);
	let t3 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t2, 40);
	let t4 = t3 + splat64_n(48u64);
	let t5 = addrs_w_n(t4, live);
	let t6 = ldj_u8_n(|j| (t5[j] as *const u8) as *const u8);
	let t7 = id058d267485aff29(l, lid0, live, x0b, x0i);
	let t8 = iota_n(0u32);
	let t9 = ix_on_n(live, t8);
	let t10 = ld_u32_n((t7.as_ptr() as *const u8) as *const u8, t9, 184);
	i57436a249912f44b(l, lid0, live, x1, t0, t6, t10);
	let t11 = i68e51a3a3fe798a6(l, lid0, live, x1);
	let t12 = Z2;
	i57436a249912f44b(l, lid0, live, x1, t11, t12, t12);
	let t13 = i271e05f276ffb34c(l, lid0, live, x1);
	i57436a249912f44b(l, lid0, live, x1, t13, t12, t12);
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i4020ca69da67609f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i18264efa02b95c6b(l, lid0, t1, x0, t2);
	}
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn i403e458849d648b1(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t16 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22: R<8>;
		let t23 = bits(&t14);
		if t23.count_ones() <= 2 {
			let t24 = words8(t16);
			let t25 = words8(t21);
			let mut t26 = [0u32; 32];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat(t24[j]);
				let t29 = splat(t25[j]);
				let t30 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs8(t26);
		} else {
			t22 = iec923a33b47f9a1a(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `layer_part`.
pub(super) unsafe fn i4067a6a477ffb86d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 4160);
	x2 = if7e9a9d8c599d6f9(l, lid0, live, t2);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 4160);
	x3 = i4a26c4572c0c3451(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any_n(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on_n(t5, t0);
		let t9 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = Z2;
		let t11 = ic3c3d5bf3f123ba8(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s_n(t11, x1);
		let t13 = t5 & t12;
		{
			let t14 = splat_n(1u32);
			let t15 = x5 + t14;
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = t5 & !t12;
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = live & t17;
	let mut t19: R<2> = t17;
	if any_n(&t18) {
		let t20 = ix_on_n(t18, t0);
		let t21 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22 = Z2;
		let t23 = ic3c3d5bf3f123ba8(l, lid0, t18, t21, x2, t22);
		let t24 = eq64_n(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = Z2;
	let t26 = live & t19;
	let t27 = live & !t19;
	{
		t25 = bsl_r(t26, x2, t25);
	}
	{
		let t28 = splat_n(4294967295u32);
		t25 = bsl_r(t27, t28, t25);
	}
	res = t25;
	return res;
}

/// `src_of`.
pub(super) unsafe fn i417f14f1afed0af9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 8] {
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
	if !any_n(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64_n(arg0 as usize as u64);
		let t1 = splat_n((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = ifa34a76351e5b729(l, lid0, live, t0, t1);
		let t2 = addrs_w_n(x4_8, live);
		let t3 = x4_8 + splat64_n(344u64);
		let t4: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w_n(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i2c980dc5553c8aba(l, lid0, live, x4_8);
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
	x4_8 = splat64_n(0u64);
	let t10 = addrs_w_n(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64_n(arg0 as usize as u64);
	let t12 = splat_n(x5_0);
	let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64_n(424u64);
	let t14 = addrs_w_n(x4_16, live);
	x4_36 = Z2;
	x6 = splat_n(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64_n(arg0 as usize as u64);
		let t16 = iaf29fa530fc3ee75(l, lid0, live, t15, x6);
		let t17 = iota_n(0u32);
		let t18 = ix_on_n(live, t17);
		let t19 = ld_u32_n((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on_n(live, t17);
		let t21 = ld_u32_n((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = i39bd1bf0a8ae12a4(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on_n(live, t17);
		x6 = ld_u32_n((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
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

/// `order_passes_more`.
pub(super) unsafe fn i420c9a0e182c07ce(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_92, mut x6_112] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifc746e9a957ed636(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	res = id97c268fb67d6501(l, lid0, live, x7, x6_112, x6_92);
	return res;
}

/// `own_row`.
pub(super) unsafe fn i426f290bdf98c706(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z2; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x1i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x1b.wrapping_add(36u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	{
		let t7 = splat_n(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any_n(&live) {
		let t8 = ix_on_n(live, t0);
		let t9 = ld_u64_n(x1b as *const u8, t8, 64);
		let t10 = t9 + splat64_n(36u64);
		let t11 = addrs_w_n(t10, live);
		let t12 = ldj_u32_n(|j| (t11[j] as *const u8) as *const u8);
		let t13 = Z2;
		let t14 = ceq_r(t12, t13);
		let t15 = live & t14;
		if any_n(&t15) {
			let t16 = ix_on_n(t15, t0);
			x3 = ld_u32_n(x1b.wrapping_add(32u64 as usize) as *const u8, t16, 64);
			let mut t17 = t15;
			loop {
				let t18 = ix_on_n(t17, t0);
				let t19 = ld_u32_n(x1b.wrapping_add(36u64 as usize) as *const u8, t18, 64);
				let t20 = clt_r(x3, t19);
				t17 = t17 & t20;
				if !any_n(&t17) { break; }
				let t21 = i3d1e59c2a5394c84(l, lid0, t17, x0b, x0i, x1b, x1i, x3, x2);
				let t22 = t17 & t21;
				{
					res = bsl_r(t22, x3, res);
					live = live & !t22;
				}
				let t23 = t17 & live;
				let t24 = splat_n(1u32);
				let t25 = x3 + t24;
				let t26 = x3;
				x3 = t25;
				t17 = t17 & live;
			}
			let t27 = t15 & live;
			if any_n(&t27) {
				let t28 = splat_n(4294967295u32);
				res = bsl_r(t27, t28, res);
				live = live & !t27;
			}
		}
		if any_n(&live) {
			let t29 = ix_on_n(live, t0);
			let t30 = ld_u64_n(x1b as *const u8, t29, 64);
			let t31 = ix_on_n(live, t0);
			let t32 = ld_u64_n(x1b as *const u8, t31, 64);
			let t33 = splat_n(112u32);
			let t34 = ie7218ad1dca5d62b(l, lid0, live, t32, t33, 8u32);
			let t35: R<2> = lo_n(t34);
			x4 = t30 + cat_w_n(t35, Z2);
			let t36 = addrs_w_n(x4, live);
			let t37 = x4 + splat64_n(0u64);
			let t38: [usize; 8] = core::array::from_fn(|j| t36[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32_n(|j| (t38[j] as *const u8) as *const u8);
			let t39 = x4 + splat64_n(4u64);
			let t40: [usize; 8] = core::array::from_fn(|j| t36[j].wrapping_add(4u64 as u64 as usize));
			let t41 = ldj_u32_n(|j| (t40[j] as *const u8) as *const u8);
			let t42 = cne_r(t41, t13);
			let t43 = live & t42;
			if any_n(&t43) {
				let t44 = x4 + splat64_n(8u64);
				let t45: [usize; 8] = core::array::from_fn(|j| t36[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16_n(|j| (t45[j] as *const u8) as *const u8);
				x7 = i7bc93112cbea6d76(l, lid0, t43, x0b, x0i, x2, x6);
				let t46 = ix_on_n(t43, t0);
				x8 = ld_u32_n(x1b.wrapping_add(32u64 as usize) as *const u8, t46, 64);
				let t47 = ix_on_n(t43, t0);
				x9 = ld_u32_n(x1b.wrapping_add(36u64 as usize) as *const u8, t47, 64);
				let mut t48 = t43;
				loop {
					let t49 = clt_r(x8, x9);
					t48 = t48 & t49;
					if !any_n(&t48) { break; }
					let t50 = x8 + x9;
					x10 = R(core::array::from_fn(|r| vshlq_u32(t50[r], vdupq_n_s32(-1))));
					let t51 = i78532fe597dd0a72(l, lid0, t48, x1b, x1i, x10, x6);
					let t52 = lt64s_n(t51, x7);
					let t53 = t48 & t52;
					{
						let t54 = splat_n(1u32);
						let t55 = x10 + t54;
						x8 = bsl_r(t53, t55, x8);
					}
					let t56 = t48 & !t52;
					{
						x9 = bsl_r(t56, x10, x9);
					}
				}
				let mut t57 = t43;
				loop {
					let t58 = ix_on_n(t57, t0);
					let t59 = ld_u32_n(x1b.wrapping_add(36u64 as usize) as *const u8, t58, 64);
					let t60 = clt_r(x8, t59);
					let t61 = t57 & t60;
					let mut t62: R<2> = t60;
					if any_n(&t61) {
						let t63 = i78532fe597dd0a72(l, lid0, t61, x1b, x1i, x8, x6);
						let t64 = eq64_n(t63, x7);
						t62 = bsl_r(t61, t64, t62);
					}
					t57 = t57 & t62;
					if !any_n(&t57) { break; }
					let t65 = i3d1e59c2a5394c84(l, lid0, t57, x0b, x0i, x1b, x1i, x8, x2);
					let t66 = t57 & t65;
					{
						res = bsl_r(t66, x8, res);
						live = live & !t66;
					}
					let t67 = t57 & live;
					let t68 = splat_n(1u32);
					let t69 = x8 + t68;
					let t70 = x8;
					x8 = t69;
					t57 = t57 & live;
				}
				let t71 = t43 & live;
				if any_n(&t71) {
					let t72 = splat_n(4294967295u32);
					res = bsl_r(t71, t72, res);
					live = live & !t71;
				}
			}
			if any_n(&live) {
				x11 = splat64_n(2611923443488327891u64);
				x12 = 0u32;
				let mut t73 = live;
				loop {
					let t74 = splat_n(x12);
					let t75 = clt_r(t74, x5);
					t73 = t73 & t75;
					if !any_n(&t73) { break; }
					let t76 = ix_on_n(t73, t0);
					let t77 = ld_u64_n(x1b as *const u8, t76, 64);
					let t78 = x4 + splat64_n(8u64);
					let t79: [usize; 8] = core::array::from_fn(|j| t36[j].wrapping_add(8u64 as u64 as usize));
					let t80 = t78 + splat64_n(2u32.wrapping_mul(x12) as u64);
					let t81: [usize; 8] = core::array::from_fn(|j| t79[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t82 = ldj_u16_n(|j| (t81[j] as *const u8) as *const u8);
					let t83 = i7bc93112cbea6d76(l, lid0, t73, x0b, x0i, x2, t82);
					let t84 = i5e51a38aae4e5a59(l, lid0, t73, t77, 0u64, x11, t83);
					x11 = bsl_w_n(t73, t84, x11);
					let t85 = t73 & live;
					let t86 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t87 = ix_on_n(live, t0);
				let t88 = ld_u64_n(x1b as *const u8, t87, 64);
				x13 = i879f1d31f6048760(l, lid0, live, t88, 0u64, t13, x11);
				x14 = 0u32;
				let mut t89 = live;
				loop {
					let t90: R<2> = lo_n(x13);
					let t91 = splat_n(x14);
					let t92 = clt_r(t91, t90);
					t89 = t89 & t92;
					if !any_n(&t89) { break; }
					let t93 = ix_on_n(t89, t0);
					let t94 = ld_u64_n(x1b as *const u8, t93, 64);
					let t95 = shr64_n(x13, 32u64 as u32);
					let t96: R<2> = lo_n(t95);
					let t97 = splat_n(x14);
					let t98 = t96 + t97;
					x15 = i90ef5dd32c47773f(l, lid0, t89, t94, 0u64, t13, t98);
					let t99 = i3d1e59c2a5394c84(l, lid0, t89, x0b, x0i, x1b, x1i, x15, x2);
					let t100 = t89 & t99;
					{
						res = bsl_r(t100, x15, res);
						live = live & !t100;
					}
					let t101 = t89 & live;
					let t102 = x14;
					x14 = x14.wrapping_add(1u32);
					t89 = t89 & live;
				}
				if any_n(&live) {
					let t103 = splat_n(4294967295u32);
					res = bsl_r(live, t103, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i4406fdc793b5f108(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i3e68c44dcc5da065(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i444101c2606a7ed9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z8; 2];
	let mut x2_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z8;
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
	let t5: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t9 = n32(live, 0);
	let t10 = if any_n(&t9) { i8d982acb6dbc7538(l, lid0, t9, n64(t6, 0), n64(t7, 0), n32(x1, 0)) } else { Z2 };
	let t11 = n32(live, 1);
	let t12 = if any_n(&t11) { i8d982acb6dbc7538(l, lid0.wrapping_add(8u32), t11, n64(t6, 1), n64(t7, 1), n32(x1, 1)) } else { Z2 };
	let t13 = n32(live, 2);
	let t14 = if any_n(&t13) { i8d982acb6dbc7538(l, lid0.wrapping_add(16u32), t13, n64(t6, 2), n64(t7, 2), n32(x1, 2)) } else { Z2 };
	let t15 = n32(live, 3);
	let t16 = if any_n(&t15) { i8d982acb6dbc7538(l, lid0.wrapping_add(24u32), t15, n64(t6, 3), n64(t7, 3), n32(x1, 3)) } else { Z2 };
	x2_8 = j32([t10, t12, t14, t16]);
	let t17 = x0 + splat64(8u64);
	let t18: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	let t20 = x0 + splat64(32u64);
	let t21: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t22 = n32(live, 0);
	let t23 = if any_n(&t22) { i5a7a3d9bc4d2314c(l, lid0, t22, n64(t19, 0), n64(t20, 0), n32(x1, 0)) } else { Z2 };
	let t24 = n32(live, 1);
	let t25 = if any_n(&t24) { i5a7a3d9bc4d2314c(l, lid0.wrapping_add(8u32), t24, n64(t19, 1), n64(t20, 1), n32(x1, 1)) } else { Z2 };
	let t26 = n32(live, 2);
	let t27 = if any_n(&t26) { i5a7a3d9bc4d2314c(l, lid0.wrapping_add(16u32), t26, n64(t19, 2), n64(t20, 2), n32(x1, 2)) } else { Z2 };
	let t28 = n32(live, 3);
	let t29 = if any_n(&t28) { i5a7a3d9bc4d2314c(l, lid0.wrapping_add(24u32), t28, n64(t19, 3), n64(t20, 3), n32(x1, 3)) } else { Z2 };
	x2_12 = j32([t23, t25, t27, t29]);
	x2_16 = 0i32 != 0;
	let mut t30 = [[0u8; 24]; 32];
	let t31 = words16(x2_0);
	let t32 = words8(x2_8);
	let t33 = words8(x2_12);
	for j in 0..32 { (t30[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t31[32 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8); (t30[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t32[j]); (t30[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t33[j]); (t30[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t30[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t30[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t30[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t30.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `src_of`.
pub(super) unsafe fn i44672e7a7c238691(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z8; 2];
	let [mut x4_8, mut x4_16] = [Z16; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = x4_8 + splat64(344u64);
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i112ab5d1cad8a56e(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 32];
		let t7 = words16(x4_8);
		let t8 = words16(x4_16);
		let t9 = words8(x4_36);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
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
	let t13 = i14dcb7a8e787edf1(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64(424u64);
	let t14 = addrs_w(x4_16, live);
	x4_36 = Z8;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = id5833010f269c4c7(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = ic464e8e9a76a3c88(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 32];
	let t28 = words16(x4_8);
	let t29 = words16(x4_16);
	let t30 = words8(x4_36);
	for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[32 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..32 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i450e5b1b51665da9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i85332921cb7fad76(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn i45572fdcc89739d3(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = ibe7cd9bdc936780a(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	return res;
}

/// `kill_less`.
pub(super) unsafe fn i455bae14c720f7a5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 16);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat_n(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = t2 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x3 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = ix_on_n(live, t0);
	let t12 = ld_u64_n(x0b as *const u8, t11, 16);
	let t13 = ix_on_n(live, t0);
	let t14 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 16);
	let t15 = t5 * x2;
	let t16 = t14 + t15;
	let t17: R<2> = lo_n(t16);
	let t18 = t12 + cat_w_n(t17, Z2);
	let t19 = addrs_w_n(t18, live);
	x4 = ldj_u32_n(|j| (t19[j] as *const u8) as *const u8);
	let t20 = cne_r(x3, x4);
	let t21 = live & t20;
	{
		let t22 = clt_r(x3, x4);
		res = bsl_r(t21, t22, res);
		live = live & !t21;
	}
	if any_n(&live) {
		let t23 = ix_on_n(live, t0);
		let t24 = ld_u64_n(x0b as *const u8, t23, 16);
		let t25 = ix_on_n(live, t0);
		let t26 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t25, 16);
		let t27 = t5 * x1;
		let t28 = t26 + t27;
		let t29: R<2> = lo_n(t28);
		let t30 = t24 + cat_w_n(t29, Z2);
		let t31 = addrs_w_n(t30, live);
		x5 = ldj_u32_n(|j| (t31[j] as *const u8) as *const u8);
		let t32 = ix_on_n(live, t0);
		let t33 = ld_u64_n(x0b as *const u8, t32, 16);
		let t34 = ix_on_n(live, t0);
		let t35 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t34, 16);
		let t36 = t5 * x2;
		let t37 = t35 + t36;
		let t38: R<2> = lo_n(t37);
		let t39 = t33 + cat_w_n(t38, Z2);
		let t40 = addrs_w_n(t39, live);
		x6 = ldj_u32_n(|j| (t40[j] as *const u8) as *const u8);
		let t41 = cne_r(x5, x6);
		let t42 = live & t41;
		{
			let t43 = clt_r(x5, x6);
			res = bsl_r(t42, t43, res);
			live = live & !t42;
		}
		if any_n(&live) {
			let t44 = clt_r(x1, x2);
			res = bsl_r(live, t44, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i45687c8a530cd5f2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_ixopen`.
pub(super) unsafe fn i45940d78d953d26a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [Z8; 4];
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
		let mut t6 = Z8;
		let t7 = splat(x3);
		x4 = i2e2f7a30dd16443e(l, lid0, t0, x0, x1b, x1i, t7);
		let t8 = ix_on(t0, t1);
		x5 = ld_u32(x1b.wrapping_add(4u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 200);
		let t9 = Z8;
		let t10 = x4 + t9;
		let t11: R<8> = lo(t10);
		let t12 = x0 + cat_w(t11, Z8);
		sta_u32(t12, t0, x5);
		x6 = 0u32;
		loop {
			let t13 = splat(x6);
			let t14 = clt_r(t13, x5);
			let t15 = t14 & t0;
			if !any(&t15) { break; }
			let t16 = ix_on(t0, t1);
			let t17 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 200);
			let t18: R<8> = R(core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(65535))));
			let t19: R<8> = lo(x4);
			let t20 = x0 + cat_w(t19, Z8);
			let t21 = t20 + splat64(8u64);
			let t22 = t21 + splat64(2u32.wrapping_mul(x6) as u64);
			sta_u16(t22, t0, t18);
			let t23 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t24 = splat(1u32);
		let t25 = ceq_r(x5, t24);
		let t26 = ix_on(t0, t1);
		let t27 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t26, 200);
		let t28 = splat(32u32);
		let t29 = t27 + t28;
		let t30: R<8> = lo(t29);
		let t31 = x0 + cat_w(t30, Z8);
		let t32 = lda_u32(t31, t0);
		let t33 = ceq_r(t32, t24);
		let t34 = t25 & t33;
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t35, 200);
		let t37: R<8> = lo(t36);
		let t38 = x0 + cat_w(t37, Z8);
		let t39 = t38 + splat64(16u64);
		let t40 = lda_u16(t39, t0);
		let t41 = ix_on(t0, t1);
		let t42 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t41, 200);
		let t43 = ceq_r(t40, t42);
		let t44 = t34 & t43;
		let t45 = t44 & t0;
		if any(&t45) {
			let t46 = splat(4u32);
			let t47 = x4 + t46;
			let t48: R<8> = lo(t47);
			let t49 = x0 + cat_w(t48, Z8);
			sta_u32(t49, t0, t24);
			t6 = t6 | t0;
		}
		let t50: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
		if any(&t50) {
			let t51 = ix_on(t0, t1);
			let t52 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t51, 200);
			let t53 = t52 + t24;
			let t54 = splat(4u32);
			let t55 = t54 * t53;
			let t56 = splat(8u32);
			let t57 = n32(t0, 0);
			let t58 = if any_n(&t57) { ice3c2905909b07c4(l, lid0, t57, arg5, 1u32, n32(t55, 0), n32(t56, 0)) } else { Z2 };
			let t59 = n32(t0, 1);
			let t60 = if any_n(&t59) { ice3c2905909b07c4(l, lid0.wrapping_add(8u32), t59, arg5, 1u32, n32(t55, 1), n32(t56, 1)) } else { Z2 };
			let t61 = n32(t0, 2);
			let t62 = if any_n(&t61) { ice3c2905909b07c4(l, lid0.wrapping_add(16u32), t61, arg5, 1u32, n32(t55, 2), n32(t56, 2)) } else { Z2 };
			let t63 = n32(t0, 3);
			let t64 = if any_n(&t63) { ice3c2905909b07c4(l, lid0.wrapping_add(24u32), t63, arg5, 1u32, n32(t55, 3), n32(t56, 3)) } else { Z2 };
			x7 = j32([t58, t60, t62, t64]);
			let t65 = ix_on(t0, t1);
			let t66 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t65, 200);
			let t67 = cgt_r(t66, t24);
			let mut t68 = Z8;
			let t69 = t0 & t67;
			let t70 = t0 & !t67;
			if any(&t69) {
				let t71 = ix_on(t69, t1);
				let t72 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t71, 200);
				t68 = bsl_r(t69, t72, t68);
			}
			{
				t68 = bsl_r(t70, t24, t68);
			}
			let t73 = t56 * t68;
			let t74 = n32(t0, 0);
			let t75 = if any_n(&t74) { ice3c2905909b07c4(l, lid0, t74, arg5, 1u32, n32(t73, 0), n32(t56, 0)) } else { Z2 };
			let t76 = n32(t0, 1);
			let t77 = if any_n(&t76) { ice3c2905909b07c4(l, lid0.wrapping_add(8u32), t76, arg5, 1u32, n32(t73, 1), n32(t56, 1)) } else { Z2 };
			let t78 = n32(t0, 2);
			let t79 = if any_n(&t78) { ice3c2905909b07c4(l, lid0.wrapping_add(16u32), t78, arg5, 1u32, n32(t73, 2), n32(t56, 2)) } else { Z2 };
			let t80 = n32(t0, 3);
			let t81 = if any_n(&t80) { ice3c2905909b07c4(l, lid0.wrapping_add(24u32), t80, arg5, 1u32, n32(t73, 3), n32(t56, 3)) } else { Z2 };
			x8 = j32([t75, t77, t79, t81]);
			let t82 = splat(4294967295u32);
			let t83 = ceq_r(x7, t82);
			let t84 = ceq_r(x8, t82);
			let t85 = t83 | t84;
			let t86 = t0 & t85;
			{
				live = live & !t86;
			}
			let t87: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
			if any(&t87) {
				let t88 = ix_on(t87, t1);
				let t89 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t88, 200);
				let t90 = t89 - t24;
				let t91 = splat(24u32);
				let t92 = x4 + t91;
				let t93: R<8> = lo(t92);
				let t94 = x0 + cat_w(t93, Z8);
				let t95 = cat_w(lo(t90), Z8);
				sta_u64(t94, t87, t95);
				let t96 = x4 + t28;
				let t97 = ix_on(t87, t1);
				let t98 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t97, 200);
				let t99 = t98 + t24;
				let t100 = n32(t87, 0);
				if any_n(&t100) { i6501d1d3d2655951(l, lid0, t100, n64(x0, 0), n32(t96, 0), n32(x7, 0), n32(t99, 0), 4u32); }
				let t101 = n32(t87, 1);
				if any_n(&t101) { i6501d1d3d2655951(l, lid0.wrapping_add(8u32), t101, n64(x0, 1), n32(t96, 1), n32(x7, 1), n32(t99, 1), 4u32); }
				let t102 = n32(t87, 2);
				if any_n(&t102) { i6501d1d3d2655951(l, lid0.wrapping_add(16u32), t102, n64(x0, 2), n32(t96, 2), n32(x7, 2), n32(t99, 2), 4u32); }
				let t103 = n32(t87, 3);
				if any_n(&t103) { i6501d1d3d2655951(l, lid0.wrapping_add(24u32), t103, n64(x0, 3), n32(t96, 3), n32(x7, 3), n32(t99, 3), 4u32); }
				let t104 = splat(40u32);
				let t105 = x4 + t104;
				let t106 = ix_on(t87, t1);
				let t107 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t106, 200);
				let t108 = n32(t87, 0);
				if any_n(&t108) { i6501d1d3d2655951(l, lid0, t108, n64(x0, 0), n32(t105, 0), n32(x8, 0), n32(t107, 0), 4u32); }
				let t109 = n32(t87, 1);
				if any_n(&t109) { i6501d1d3d2655951(l, lid0.wrapping_add(8u32), t109, n64(x0, 1), n32(t105, 1), n32(x8, 1), n32(t107, 1), 4u32); }
				let t110 = n32(t87, 2);
				if any_n(&t110) { i6501d1d3d2655951(l, lid0.wrapping_add(16u32), t110, n64(x0, 2), n32(t105, 2), n32(x8, 2), n32(t107, 2), 4u32); }
				let t111 = n32(t87, 3);
				if any_n(&t111) { i6501d1d3d2655951(l, lid0.wrapping_add(24u32), t111, n64(x0, 3), n32(t105, 3), n32(x8, 3), n32(t107, 3), 4u32); }
				let t112 = splat(48u32);
				let t113 = x4 + t112;
				let t114 = ix_on(t87, t1);
				let t115 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t114, 200);
				let t116 = t54 * t115;
				let t117 = x8 + t116;
				let t118 = ix_on(t87, t1);
				let t119 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t118, 200);
				let t120 = n32(t87, 0);
				if any_n(&t120) { i6501d1d3d2655951(l, lid0, t120, n64(x0, 0), n32(t113, 0), n32(t117, 0), n32(t119, 0), 4u32); }
				let t121 = n32(t87, 1);
				if any_n(&t121) { i6501d1d3d2655951(l, lid0.wrapping_add(8u32), t121, n64(x0, 1), n32(t113, 1), n32(t117, 1), n32(t119, 1), 4u32); }
				let t122 = n32(t87, 2);
				if any_n(&t122) { i6501d1d3d2655951(l, lid0.wrapping_add(16u32), t122, n64(x0, 2), n32(t113, 2), n32(t117, 2), n32(t119, 2), 4u32); }
				let t123 = n32(t87, 3);
				if any_n(&t123) { i6501d1d3d2655951(l, lid0.wrapping_add(24u32), t123, n64(x0, 3), n32(t113, 3), n32(t117, 3), n32(t119, 3), 4u32); }
			}
		}
		let t124 = t0 & live;
		let t125 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `text_utf8`.
pub(super) unsafe fn i462c933cbe627736(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any_n(&t2) {
		sta_u32_n(x1, t2, x0);
		let t3 = splat_n(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = splat_n(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any_n(&t6) {
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat_n(192u32);
			let t9 = t8 | t7;
			let t10 = splat_n(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			sta_u32_n(x1, t6, t14);
			let t15 = splat_n(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any_n(&live) {
			let t16 = splat_n(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any_n(&t18) {
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat_n(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat_n(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				sta_u32_n(x1, t18, t31);
				let t32 = splat_n(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any_n(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat_n(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat_n(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<2> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				sta_u32_n(x1, live, t50);
				let t51 = splat_n(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `order_passes_items_n`.
pub(super) unsafe fn i46e6385abd62a547(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_92, mut x6_112, mut x6_120] = [Z8; 3];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifc746e9a957ed636(l, lid0, live, arg0, x1, x2);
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
	x7 = i14dcb7a8e787edf1(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = Z8;
	let t10 = live & x6_120;
	let t11 = live & !x6_120;
	{
		let t12 = Z8;
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let t13: R<8>;
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let t15 = words16(x7);
			let t16 = words8(x6_112);
			let t17 = words8(x6_92);
			let mut t18 = [0u32; 32];
			let mut t19 = t14;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = splat(t16[j]);
				let t22 = splat(t17[j]);
				let t23 = ia844d1631f17b13c(l, lid0, splat(u32::MAX), t20, t21, t22);
				t18[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t13 = regs8(t18);
		} else {
			t13 = ia844d1631f17b13c(l, lid0, t11, x7, x6_112, x6_92);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `shape_ix_key`.
pub(super) unsafe fn i4706099bf0f90c7a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64_n(x3.wrapping_add(4u32) as u64);
	let t1 = addrs_w_n(t0, live);
	x4 = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat_n(x5);
		let t4 = clt_r(t3, x4);
		t2 = t2 & t4;
		if !any_n(&t2) { break; }
		let t5 = x0 + splat64_n(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t6 = addrs_w_n(t5, t2);
		let t7 = ldj_u8_n(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x2 + splat64_n((x5 as u64).wrapping_mul(4u64));
		sta_u32_n(t8, t2, t7);
		let t9 = t2 & live;
		let t10 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i47ee47e1a735a2b7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i4852990d000d60e1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u64_n(x0b as *const u8, t4, 24);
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
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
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
			let t24 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 24);
			let t25 = clt_r(x4, t24);
			let t26 = ix_on_n(t16, t0);
			let t27 = ld_u64_n(x0b as *const u8, t26, 24);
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
		let t38 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 24);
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
		let t46 = ld_u64_n(x0b as *const u8, t45, 24);
		let t47 = ix_on_n(t44, t0);
		let t48 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 24);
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
		let t54 = ld_u64_n(x0b as *const u8, t53, 24);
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
			let t66 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t65, 24);
			let t67 = clt_r(t64, t66);
			let t68 = t62 & t67;
			let t69 = ix_on_n(live, t0);
			let t70 = ld_u64_n(x0b as *const u8, t69, 24);
			let t71: R<2> = lo_n(x5);
			let t72 = t70 + cat_w_n(t71, Z2);
			let t73 = addrs_w_n(t72, live);
			let t74 = ldj_u8_n(|j| (t73[j] as *const u8) as *const u8);
			let t75 = splat_n(92i32 as u32);
			let t76 = ceq_r(t74, t75);
			let t77 = t68 & t76;
			let t78 = ix_on_n(live, t0);
			let t79 = ld_u64_n(x0b as *const u8, t78, 24);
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
				let t90 = ld_u64_n(x0b as *const u8, t89, 24);
				let t91 = splat_n(2u32);
				let t92 = x5 + t91;
				let t93 = ix_on_n(t88, t0);
				let t94 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t93, 24);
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
					let t100 = ld_u64_n(x0b as *const u8, t99, 24);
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

/// `sk_register`.
pub(super) unsafe fn i49542cd2063b140d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		let t1 = x0 + splat64(51536u64);
		let t2 = splat(32u32);
		let t3 = x1 * t2;
		let t4 = splat(x2);
		let t5 = t3 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t7[r])));
		let t9: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t7[r])));
		let t10 = cat_w(t8, t9);
		let t11 = t1 + t10;
		let t12 = lda_u32(t11, live);
		let t13 = Z8;
		let t14 = cgt_r(t12, t13);
		let t15 = t14 & live;
		if any(&t15) {
			res = x2 as u8;
			return res;
		}
		let t16 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn i49c910f5b3ad1f9e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = t0 & t1;
	return res;
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i4a26c4572c0c3451(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = if7e9a9d8c599d6f9(l, lid0, live, x0);
	let t1 = i12765e1ca4737461(l, lid0, live, x0, 0u64);
	res = t0 + t1;
	return res;
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn i4a4d376b2ddc7300(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any_n(&live) { return res; }
	x3 = a0.wrapping_add(x1 as u64);
	res = (x3 & (!(x2.wrapping_sub(1u32) as u64))).wrapping_add(((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64) as u64);
	return res;
}

/// `intern_scan_inner`.
pub(super) unsafe fn i4ad59dc495be776d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [Z8; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [Z16; 15];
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
	let t16 = i4c85675332523968(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = ia9128b6d8edd236c(l, lid0, splat(u32::MAX), t19);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t21, t22);
	let t23 = addrs_w(x17, splat(u32::MAX));
	let t24 = iota(0u32);
	let t25 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	x18 = ifbb8f552ae6be899(l, lid0, splat(u32::MAX), t25);
	let t26 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	let t27 = splat(1u32);
	let t28 = x18 - t27;
	let t29 = i686cc659cedf39ca(l, lid0, splat(u32::MAX), t26, t28);
	let t30 = iea200951c49cb80f(l, lid0, splat(u32::MAX), t29.as_ptr() as *const u8, 0u32);
	let t31 = ibe07b04a4b602632(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, t29.as_ptr() as *const u8, 0u32, t30);
	let t32 = splat(4294967295u32);
	let t33 = ceq_r(t31, t32);
	let mut t34 = Z8;
	let t35 = !t33;
	{
		t34 = bsl_r(t33, x18, t34);
	}
	{
		t34 = bsl_r(t35, t0, t34);
	}
	x20 = t34;
	let t36 = splat(2u32);
	let t37 = x20 + t36;
	let t38 = ib5a69d77eab126c2(l, lid0, splat(u32::MAX), x17);
	let t39 = t36 * t38;
	x21 = t37 + t39;
	x22 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 0u32);
	x23 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 16u32);
	x24 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 24u32);
	let t40 = i5dd8f9e2a914685b(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 48u32);
	let t41 = t40 + splat64(1u64);
	let t42 = splat(4u32);
	let (mut t43xl, mut t43xh, mut t43yl, mut t43yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	vst1q_u32(t43xl.as_mut_ptr().add(0), t41[0]); vst1q_u32(t43xh.as_mut_ptr().add(0), t41[8]); vst1q_u32(t43yl.as_mut_ptr().add(0), t42[0]); vst1q_u32(t43yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(4), t41[1]); vst1q_u32(t43xh.as_mut_ptr().add(4), t41[9]); vst1q_u32(t43yl.as_mut_ptr().add(4), t42[1]); vst1q_u32(t43yh.as_mut_ptr().add(4), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(8), t41[2]); vst1q_u32(t43xh.as_mut_ptr().add(8), t41[10]); vst1q_u32(t43yl.as_mut_ptr().add(8), t42[2]); vst1q_u32(t43yh.as_mut_ptr().add(8), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(12), t41[3]); vst1q_u32(t43xh.as_mut_ptr().add(12), t41[11]); vst1q_u32(t43yl.as_mut_ptr().add(12), t42[3]); vst1q_u32(t43yh.as_mut_ptr().add(12), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(16), t41[4]); vst1q_u32(t43xh.as_mut_ptr().add(16), t41[12]); vst1q_u32(t43yl.as_mut_ptr().add(16), t42[4]); vst1q_u32(t43yh.as_mut_ptr().add(16), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(20), t41[5]); vst1q_u32(t43xh.as_mut_ptr().add(20), t41[13]); vst1q_u32(t43yl.as_mut_ptr().add(20), t42[5]); vst1q_u32(t43yh.as_mut_ptr().add(20), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(24), t41[6]); vst1q_u32(t43xh.as_mut_ptr().add(24), t41[14]); vst1q_u32(t43yl.as_mut_ptr().add(24), t42[6]); vst1q_u32(t43yh.as_mut_ptr().add(24), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(28), t41[7]); vst1q_u32(t43xh.as_mut_ptr().add(28), t41[15]); vst1q_u32(t43yl.as_mut_ptr().add(28), t42[7]); vst1q_u32(t43yh.as_mut_ptr().add(28), Z);
	for j in 0..32 { let q = (((t43xh[j] as u64) << 32 | t43xl[j] as u64) as u64).checked_div(((t43yh[j] as u64) << 32 | t43yl[j] as u64) as u64).unwrap_or(0) as u64; t43xl[j] = q as u32; t43xh[j] = (q >> 32) as u32; }
	let t44: R<8> = R([vld1q_u32(t43xl.as_ptr().add(0)), vld1q_u32(t43xl.as_ptr().add(4)), vld1q_u32(t43xl.as_ptr().add(8)), vld1q_u32(t43xl.as_ptr().add(12)), vld1q_u32(t43xl.as_ptr().add(16)), vld1q_u32(t43xl.as_ptr().add(20)), vld1q_u32(t43xl.as_ptr().add(24)), vld1q_u32(t43xl.as_ptr().add(28))]);
	let t45: R<8> = R([vld1q_u32(t43xh.as_ptr().add(0)), vld1q_u32(t43xh.as_ptr().add(4)), vld1q_u32(t43xh.as_ptr().add(8)), vld1q_u32(t43xh.as_ptr().add(12)), vld1q_u32(t43xh.as_ptr().add(16)), vld1q_u32(t43xh.as_ptr().add(20)), vld1q_u32(t43xh.as_ptr().add(24)), vld1q_u32(t43xh.as_ptr().add(28))]);
	let t46 = cat_w(t44, t45);
	x25 = t46 * splat64(3u64);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x27);
		let t49 = clt_r(t48, x21);
		t47 = t47 & t49;
		if !any(&t47) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t32;
		let t50 = iota(x28);
		let t51 = clt_r(t50, x21);
		let t52 = t47 & t51;
		if any(&t52) {
			let t53: R<8> = R(core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168))));
			let t54: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168))));
			let t55 = cat_w(lo(t53), lo(t54));
			let t56 = splat64((t16.as_ptr() as *const u8) as usize as u64) + t55;
			let t57 = cat_w(lo(t56), hi(t56));
			let t58 = id2323a5225c38fd8(l, lid0, t52, t57, x17, x20, t50);
			let t59 = ix_on(t52, t24);
			let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 32);
			x29_0 = bsl_r(t52, t60, x29_0);
			let t61 = ix_on(t52, t24);
			let t62 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 32);
			x29_4 = bsl_r(t52, t62, x29_4);
			let t63 = ix_on(t52, t24);
			let t64 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(8) as *const u8, t63, 32);
			x29_8 = bsl_r(t52, t64, x29_8);
			let t65 = ix_on(t52, t24);
			let t66 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(12) as *const u8, t65, 32);
			x29_12 = bsl_r(t52, t66, x29_12);
			let t67 = ix_on(t52, t24);
			let t68 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(16) as *const u8, t67, 32);
			x29_16 = bsl_r(t52, t68, x29_16);
			let t69 = ix_on(t52, t24);
			let t70 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(20) as *const u8, t69, 32);
			x29_20 = bsl_r(t52, t70, x29_20);
			let t71 = ix_on(t52, t24);
			let t72 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(24) as *const u8, t71, 32);
			let t73 = tst_r(t72, t72);
			x29_24 = bsl_r(t52, t73, x29_24);
			let t74 = ix_on(t52, t24);
			let t75 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(25) as *const u8, t74, 32);
			let t76 = tst_r(t75, t75);
			x29_25 = bsl_r(t52, t76, x29_25);
			let t77 = ix_on(t52, t24);
			let t78 = ld_u16((t58.as_ptr() as *const u8).wrapping_add(26) as *const u8, t77, 32);
			x29_26 = bsl_r(t52, t78, x29_26);
			let t79 = ix_on(t52, t24);
			let t80 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(28) as *const u8, t79, 32);
			x29_28 = bsl_r(t52, t80, x29_28);
		}
		let mut t81 = Z16;
		let t82 = t47 & x29_24;
		let t83 = t47 & !x29_24;
		if any(&t82) {
			let mut t84 = [[0u8; 32]; 32];
			let t85 = words8(x29_0);
			let t86 = words8(x29_4);
			let t87 = words8(x29_8);
			let t88 = words8(x29_12);
			let t89 = words8(x29_16);
			let t90 = words8(x29_20);
			let t91 = words8(x29_24);
			let t92 = words8(x29_25);
			let t93 = words8(x29_26);
			let t94 = words8(x29_28);
			for j in 0..32 { (t84[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t85[j]); (t84[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t86[j]); (t84[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t87[j]); (t84[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t88[j]); (t84[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t89[j]); (t84[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t90[j]); (t84[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t91[j] != 0); (t84[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t92[j] != 0); (t84[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t93[j] as u16); (t84[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
			let t95: R<16>;
			let t96 = bits(&t82);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 64];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99: *const u8 = ((t84.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t100 = splat(u32::MAX);
					let t101 = n32(t100, 0);
					let t102 = if any_n(&t101) { ibf23fc32de7e719f(l, lid0, t101, t99) } else { Z4 };
					let t103 = n32(t100, 1);
					let t104 = if any_n(&t103) { ibf23fc32de7e719f(l, lid0.wrapping_add(8u32), t103, t99) } else { Z4 };
					let t105 = n32(t100, 2);
					let t106 = if any_n(&t105) { ibf23fc32de7e719f(l, lid0.wrapping_add(16u32), t105, t99) } else { Z4 };
					let t107 = n32(t100, 3);
					let t108 = if any_n(&t107) { ibf23fc32de7e719f(l, lid0.wrapping_add(24u32), t107, t99) } else { Z4 };
					let t109 = j64([t102, t104, t106, t108]);
					t97[j] = vgetq_lane_u32::<0>(t109[0]);
					t97[32 + j] = vgetq_lane_u32::<0>(t109[8]);
				}
				t95 = regs16(t97);
			} else {
				t95 = i64ed45169242bd0d(l, lid0, t82, t84.as_ptr() as *const u8, 0u32);
			}
			t81 = bsl_w(t82, t95, t81);
		}
		{
			let t110 = splat64(0u64);
			t81 = bsl_w(t83, t110, t81);
		}
		x30 = t81;
		let mut t111 = Z8;
		let t112 = t47 & x29_24;
		let t113 = t47 & !x29_24;
		if any(&t112) {
			let mut t114 = [[0u8; 32]; 32];
			let t115 = words8(x29_0);
			let t116 = words8(x29_4);
			let t117 = words8(x29_8);
			let t118 = words8(x29_12);
			let t119 = words8(x29_16);
			let t120 = words8(x29_20);
			let t121 = words8(x29_24);
			let t122 = words8(x29_25);
			let t123 = words8(x29_26);
			let t124 = words8(x29_28);
			for j in 0..32 { (t114[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t115[j]); (t114[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t116[j]); (t114[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t117[j]); (t114[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t118[j]); (t114[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t119[j]); (t114[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t120[j]); (t114[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t121[j] != 0); (t114[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t122[j] != 0); (t114[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t123[j] as u16); (t114[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t124[j]); }
			let t125: R<8>;
			let t126 = bits(&t112);
			if t126.count_ones() <= 2 {
				let t127 = words16(x30);
				let mut t128 = [0u32; 32];
				let mut t129 = t126;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t131: *const u8 = ((t114.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t132 = splat64((t127[32 + j] as u64) << 32 | t127[j] as u64);
					let t133 = splat(u32::MAX);
					let t134 = n32(t133, 0);
					let t135 = if any_n(&t134) { iab38b58b73a394b0(l, lid0, t134, t130, t131, n64(t132, 0)) } else { Z2 };
					let t136 = n32(t133, 1);
					let t137 = if any_n(&t136) { iab38b58b73a394b0(l, lid0.wrapping_add(8u32), t136, t130, t131, n64(t132, 1)) } else { Z2 };
					let t138 = n32(t133, 2);
					let t139 = if any_n(&t138) { iab38b58b73a394b0(l, lid0.wrapping_add(16u32), t138, t130, t131, n64(t132, 2)) } else { Z2 };
					let t140 = n32(t133, 3);
					let t141 = if any_n(&t140) { iab38b58b73a394b0(l, lid0.wrapping_add(24u32), t140, t130, t131, n64(t132, 3)) } else { Z2 };
					let t142 = j32([t135, t137, t139, t141]);
					t128[j] = vgetq_lane_u32::<0>(t142[0]);
				}
				t125 = regs8(t128);
			} else {
				t125 = id5d22674599513e0(l, lid0, t112, t20.as_ptr() as *const u8, 0u32, t114.as_ptr() as *const u8, 0u32, x30);
			}
			t111 = bsl_r(t112, t125, t111);
		}
		{
			t111 = bsl_r(t113, t32, t111);
		}
		x31 = t111;
		let t143 = x29_24 & x29_25;
		let t144 = ceq_r(x31, t32);
		x32 = t143 & t144;
		let mut t145 = Z8;
		let t146 = t47 & x32;
		let t147 = t47 & !x32;
		{
			t145 = bsl_r(t146, t50, t145);
		}
		{
			t145 = bsl_r(t147, t32, t145);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t148 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t149 = 2u32 as usize;
			stj_u32(t47, t145, |j| t148.add(j * t149) as *mut u8);
		} else {
			let t150: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t151 = words8(t150);
			stj_u32(t47, t145, |j| (arg8_x7 as *mut u32).add(t151[j] as usize) as *mut u8);
		}
		let t152: R<8> = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t153 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t154 = 2u32 as usize;
			stj_u32(t47, t152, |j| t153.add(j * t154) as *mut u8);
		} else {
			let t155: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t156 = words8(t155);
			stj_u32(t47, t152, |j| (arg8_x7 as *mut u32).add(t156[j] as usize) as *mut u8);
		}
		i69f5de72baf24582(l, lid0, t47);
		x33 = t32;
		x34 = 0u32;
		let mut t157 = t47;
		loop {
			let t158 = iota(x9);
			let t159 = splat(x34);
			let t160 = cgt_r(t158, t159);
			let t161 = x32 & t160;
			let t162 = ceq_r(x33, t32);
			let t163 = t161 & t162;
			t157 = t157 & t163;
			if !any(&t157) { break; }
			let mut t164 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t165: R<8> = lo(x30);
				let t166 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t164 = ceq_r(t166, t165);
			}
			let t167 = t157 & t164;
			let mut t168: R<8> = t164;
			if any(&t167) {
				let t169: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t170: R<8> = R(core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168))));
				let t171: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168))));
				let t172 = cat_w(lo(t170), lo(t171));
				let t173 = splat64((t16.as_ptr() as *const u8) as usize as u64) + t172;
				let t174 = cat_w(lo(t173), hi(t173));
				let t175 = splat(t169);
				let t176 = id2323a5225c38fd8(l, lid0, t167, t174, x17, x20, t175);
				let mut t177 = [[0u8; 32]; 32];
				let t178 = words8(x29_0);
				let t179 = words8(x29_4);
				let t180 = words8(x29_8);
				let t181 = words8(x29_12);
				let t182 = words8(x29_16);
				let t183 = words8(x29_20);
				let t184 = words8(x29_24);
				let t185 = words8(x29_25);
				let t186 = words8(x29_26);
				let t187 = words8(x29_28);
				for j in 0..32 { (t177[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t178[j]); (t177[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t179[j]); (t177[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t180[j]); (t177[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t181[j]); (t177[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t182[j]); (t177[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t183[j]); (t177[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t184[j] != 0); (t177[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t185[j] != 0); (t177[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t186[j] as u16); (t177[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t187[j]); }
				let t188 = ieab211876483d105(l, lid0, t167, t176.as_ptr() as *const u8, 0u32, t177.as_ptr() as *const u8, 0u32);
				t168 = bsl_r(t167, t188, t168);
			}
			let t189 = t157 & t168;
			{
				let t190 = splat(x34);
				x33 = bsl_r(t189, t190, x33);
			}
			let t191 = t157 & live;
			let t192 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t193 = ceq_r(x33, t32);
		x35 = x32 & t193;
		let mut t194 = Z8;
		let t195 = t47 & x35;
		let t196 = t47 & !x35;
		if any(&t195) {
			let mut t197 = [[0u8; 32]; 32];
			let t198 = words8(x29_0);
			let t199 = words8(x29_4);
			let t200 = words8(x29_8);
			let t201 = words8(x29_12);
			let t202 = words8(x29_16);
			let t203 = words8(x29_20);
			let t204 = words8(x29_24);
			let t205 = words8(x29_25);
			let t206 = words8(x29_26);
			let t207 = words8(x29_28);
			for j in 0..32 { (t197[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t198[j]); (t197[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t199[j]); (t197[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t200[j]); (t197[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t201[j]); (t197[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t202[j]); (t197[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t203[j]); (t197[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t204[j] != 0); (t197[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t205[j] != 0); (t197[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t206[j] as u16); (t197[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t207[j]); }
			let t208: R<8>;
			let t209 = bits(&t195);
			if t209.count_ones() <= 2 {
				let mut t210 = [0u32; 32];
				let mut t211 = t209;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = ((t197.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t213 = splat(u32::MAX);
					let t214 = n32(t213, 0);
					let t215 = if any_n(&t214) { ic91e69e09c6de9ff(l, lid0, t214, t212) } else { Z2 };
					let t216 = n32(t213, 1);
					let t217 = if any_n(&t216) { ic91e69e09c6de9ff(l, lid0.wrapping_add(8u32), t216, t212) } else { Z2 };
					let t218 = n32(t213, 2);
					let t219 = if any_n(&t218) { ic91e69e09c6de9ff(l, lid0.wrapping_add(16u32), t218, t212) } else { Z2 };
					let t220 = n32(t213, 3);
					let t221 = if any_n(&t220) { ic91e69e09c6de9ff(l, lid0.wrapping_add(24u32), t220, t212) } else { Z2 };
					let t222 = j32([t215, t217, t219, t221]);
					t210[j] = vgetq_lane_u32::<0>(t222[0]);
				}
				t208 = regs8(t210);
			} else {
				t208 = i5c79c397b19f1309(l, lid0, t195, t197.as_ptr() as *const u8, 0u32);
			}
			t194 = bsl_r(t195, t208, t194);
		}
		{
			t194 = bsl_r(t196, t0, t194);
		}
		x36 = t194;
		let mut t223 = Z8;
		let t224 = t47 & x35;
		let t225 = t47 & !x35;
		{
			t223 = bsl_r(t224, t27, t223);
		}
		{
			t223 = bsl_r(t225, t0, t223);
		}
		let t226 = i3ebf1609fc7aaec5(l, lid0, t47, t223, x9, x10, arg8);
		let t227 = ix_on(t47, t24);
		x37_0 = ld_u32((t226.as_ptr() as *const u8) as *const u8, t227, 8);
		let t228 = i3ebf1609fc7aaec5(l, lid0, t47, x36, x9, x10, arg8);
		let t229 = ix_on(t47, t24);
		x38_0 = ld_u32((t228.as_ptr() as *const u8) as *const u8, t229, 8);
		x39 = i5dd8f9e2a914685b(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 32u32);
		x40 = i5dd8f9e2a914685b(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 40u32);
		x41 = i5dd8f9e2a914685b(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 56u32);
		let t230: R<8> = lo(x37_0);
		let t231 = x39 + cat_w(t230, Z8);
		let t232 = lt64(t231, x23);
		let t233 = x35 & t232;
		let t234: R<8> = lo(x38_0);
		let t235 = x40 + cat_w(t234, Z8);
		let t236: R<8> = lo(x36);
		let t237 = t235 + cat_w(t236, Z8);
		let t238 = ge64(x24, t237);
		let t239 = t233 & t238;
		let t240: R<8> = lo(x37_0);
		let t241 = x41 + cat_w(t240, Z8);
		let t242 = lt64(t241, x25);
		x42 = t239 & t242;
		x43 = t32;
		let t243 = t47 & x42;
		if any(&t243) {
			let t244 = ie2300e61e20da63e(l, lid0, t243, t20.as_ptr() as *const u8, 0u32, 88u32, 1u32);
			let t245 = t244 + x40;
			let t246: R<8> = lo(x38_0);
			x44 = t245 + cat_w(t246, Z8);
			x45 = x29_8;
			let mut t247 = t243;
			loop {
				let mut t248 = [[0u8; 32]; 32];
				let t249 = words8(x29_0);
				let t250 = words8(x29_4);
				let t251 = words8(x29_8);
				let t252 = words8(x29_12);
				let t253 = words8(x29_16);
				let t254 = words8(x29_20);
				let t255 = words8(x29_24);
				let t256 = words8(x29_25);
				let t257 = words8(x29_26);
				let t258 = words8(x29_28);
				for j in 0..32 { (t248[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t249[j]); (t248[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t250[j]); (t248[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t251[j]); (t248[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t252[j]); (t248[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t253[j]); (t248[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t254[j]); (t248[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t255[j] != 0); (t248[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t256[j] != 0); (t248[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t257[j] as u16); (t248[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t258[j]); }
				let t259 = t248.as_ptr() as *const u8;
				let t260 = i20da87fa50dd27d7(l, lid0, t247, t259, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t247, t260, x47);
				let t261 = cne_r(t260, t0);
				let t262 = cne_r(x47, t32);
				let t263 = t261 & t262;
				t247 = t247 & t263;
				if !any(&t247) { break; }
				x48 = 0u32;
				let mut t264 = t247;
				loop {
					let t265 = splat(x48);
					let t266 = clt_r(t265, x47);
					t264 = t264 & t266;
					if !any(&t264) { break; }
					let t267: R<8> = R(core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32)))));
					let t268: R<8> = R(core::array::from_fn(|r| vandq_u32(t267[r], vdupq_n_u32(255))));
					let t269 = ix_on(t264, t24);
					let t270 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t269, 16);
					let t271 = x44 + splat64(1u64);
					let t272 = x44;
					x44 = bsl_w(t264, t271, x44);
					let t273 = t270 + t272;
					sta_u8(t273, t264, t268);
					let t274 = t264 & live;
					let t275 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t276: R<8> = lo(x38_0);
			let t277 = x40 + cat_w(t276, Z8);
			let t278: R<8> = lo(x36);
			let t279 = t277 + cat_w(t278, Z8);
			let t280 = ix_on(t243, t24);
			let t281 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t280, 16);
			let t282 = ie2300e61e20da63e(l, lid0, t243, t20.as_ptr() as *const u8, 0u32, 64u32, 8u32);
			let t283: R<8> = lo(x37_0);
			let t284 = x39 + cat_w(t283, Z8);
			let t285 = splat64(8u64) * t284;
			let t286 = t282 + t285;
			let t287 = t281 + t286;
			sta_u64(t287, t243, t279);
			let t288 = ix_on(t243, t24);
			let t289 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t288, 16);
			let t290 = ie2300e61e20da63e(l, lid0, t243, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
			let t291: R<8> = lo(x37_0);
			let t292 = x39 + cat_w(t291, Z8);
			let t293 = splat64(8u64) * t292;
			let t294 = t290 + t293;
			let t295 = t289 + t294;
			sta_u64(t295, t243, x30);
			let t296 = x22 + x39;
			let t297: R<8> = lo(x37_0);
			let t298 = t296 + cat_w(t297, Z8);
			let t299: R<8> = lo(t298);
			x43 = bsl_r(t243, t299, x43);
		}
		let t300 = (x26 as *mut u32).add(x9 as usize);
		if all(&t47) {
			vst1q_u32(t300.add(0), x43[0]);
			vst1q_u32(t300.add(4), x43[1]);
			vst1q_u32(t300.add(8), x43[2]);
			vst1q_u32(t300.add(12), x43[3]);
			vst1q_u32(t300.add(16), x43[4]);
			vst1q_u32(t300.add(20), x43[5]);
			vst1q_u32(t300.add(24), x43[6]);
			vst1q_u32(t300.add(28), x43[7]);
		} else {
			stj_u32(t47, x43, |j| t300.add(j) as *mut u8);
		}
		let mut t301 = Z8;
		let t302 = t47 & x42;
		let t303 = t47 & !x42;
		{
			t301 = bsl_r(t302, t27, t301);
		}
		{
			t301 = bsl_r(t303, t0, t301);
		}
		x49 = i72356638ef934b81(l, lid0, t47, t301, x9, x10, arg8);
		let mut t304 = Z8;
		let t305 = t47 & x42;
		let t306 = t47 & !x42;
		{
			t304 = bsl_r(t305, x36, t304);
		}
		{
			t304 = bsl_r(t306, t0, t304);
		}
		x50 = i72356638ef934b81(l, lid0, t47, t304, x9, x10, arg8);
		ibee3cd598e607d4b(l, lid0, t47);
		let t307 = iota(x9);
		let t308 = ceq_r(t307, t0);
		let t309 = splat(if x49 > 0u32 { u32::MAX } else { 0 });
		let t310 = t308 & t309;
		let t311 = t47 & t310;
		if any(&t311) {
			x51 = ie2300e61e20da63e(l, lid0, t311, t20.as_ptr() as *const u8, 0u32, 80u32, 8u32);
			x52 = i5dd8f9e2a914685b(l, lid0, t311, t20.as_ptr() as *const u8, 0u32, 48u32);
			x53 = x39;
			let mut t312 = t311;
			loop {
				let t313 = x39 + splat64(x49 as u64);
				let t314 = lt64(x53, t313);
				t312 = t312 & t314;
				if !any(&t312) { break; }
				let t315 = ix_on(t312, t24);
				let t316 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t315, 16);
				let t317 = ie2300e61e20da63e(l, lid0, t312, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
				let t318 = splat64(8u64) * x53;
				let t319 = t317 + t318;
				let t320 = t316 + t319;
				x54 = lda_u64(t320, t312);
				x55 = x54 & x52;
				loop {
					let t321 = ix_on(t312, t24);
					let t322 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t321, 16);
					let t323 = splat64(8u64) * x55;
					let t324 = x51 + t323;
					let t325 = t322 + t324;
					let t326 = lda_u64(t325, t312);
					let t327 = ne64(t326, splat64(0u64));
					let t328 = t327 & t312;
					if !any(&t328) { break; }
					let t329 = x55 + splat64(1u64);
					x55 = t329 & x52;
				}
				let t330 = x54 & splat64(18446744069414584320u64);
				let t331 = x22 + x53;
				let t332 = t331 + splat64(1u64);
				let t333 = t330 | t332;
				let t334 = ix_on(t312, t24);
				let t335 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t334, 16);
				let t336 = splat64(8u64) * x55;
				let t337 = x51 + t336;
				let t338 = t335 + t337;
				sta_u64(t338, t312, t333);
				let t339 = t312 & live;
				let t340 = x53 + splat64(1u64);
				let t341 = x53;
				x53 = bsl_w(t339, t340, x53);
			}
			let t342 = x41 + splat64(x49 as u64);
			let t343 = ix_on(t311, t24);
			let t344 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t343, 16);
			let t345 = ix_on(t311, t24);
			let t346 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t345, 16);
			let t347 = t346 + splat64(56u64);
			let t348 = t344 + t347;
			sta_u64(t348, t311, t342);
			let t349 = x40 + splat64(x50 as u64);
			let t350 = ix_on(t311, t24);
			let t351 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t350, 16);
			let t352 = ix_on(t311, t24);
			let t353 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t352, 16);
			let t354 = t353 + splat64(40u64);
			let t355 = t351 + t354;
			sta_u64(t355, t311, t349);
			let t356 = x39 + splat64(x49 as u64);
			let t357 = ix_on(t311, t24);
			let t358 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t357, 16);
			let t359 = ix_on(t311, t24);
			let t360 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t359, 16);
			let t361 = t360 + splat64(32u64);
			let t362 = t358 + t361;
			sta_u64(t362, t311, t356);
		}
		ibee3cd598e607d4b(l, lid0, t47);
		let t363 = cne_r(x29_28, t32);
		let t364 = x29_24 & t363;
		let t365 = t47 & t364;
		if any(&t365) {
			x56 = x31;
			let t366 = !x29_25;
			let t367 = ceq_r(x31, t32);
			let t368 = t366 & t367;
			let t369 = t365 & t368;
			if any(&t369) {
				let mut t370 = [[0u8; 32]; 32];
				let t371 = words8(x29_0);
				let t372 = words8(x29_4);
				let t373 = words8(x29_8);
				let t374 = words8(x29_12);
				let t375 = words8(x29_16);
				let t376 = words8(x29_20);
				let t377 = words8(x29_24);
				let t378 = words8(x29_25);
				let t379 = words8(x29_26);
				let t380 = words8(x29_28);
				for j in 0..32 { (t370[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t371[j]); (t370[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t372[j]); (t370[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t373[j]); (t370[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t374[j]); (t370[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t375[j]); (t370[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t376[j]); (t370[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t377[j] != 0); (t370[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t378[j] != 0); (t370[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t379[j] as u16); (t370[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t380[j]); }
				x57 = id5d22674599513e0(l, lid0, t369, t20.as_ptr() as *const u8, 0u32, t370.as_ptr() as *const u8, 0u32, x30);
				let t381 = cne_r(x57, t32);
				let t382 = x22 + x39;
				let t383: R<8> = lo(x37_0);
				let t384 = t382 + cat_w(t383, Z8);
				let t385: R<8> = lo(x57);
				let t386 = lt64(cat_w(t385, Z8), t384);
				let t387 = t381 & t386;
				let mut t388 = Z8;
				let t389 = t369 & t387;
				let t390 = t369 & !t387;
				{
					t388 = bsl_r(t389, x57, t388);
				}
				{
					t388 = bsl_r(t390, t0, t388);
				}
				x56 = bsl_r(t369, t388, x56);
			}
			let t391 = t365 & !t368;
			if any(&t391) {
				let t392 = t391 & x35;
				{
					x56 = bsl_r(t392, x43, x56);
				}
				let t393 = t391 & !x35;
				if any(&t393) {
					let t394 = t393 & x32;
					if any(&t394) {
						let t395 = ix_on(t394, x33);
						let t396 = x26 as *const u32;
						let mut t397 = Z8;
						let t398 = words8(t395);
						t397 = ldj_u32(|j| t396.add(t398[j] as usize) as *const u8);
						x56 = bsl_r(t394, t397, x56);
					}
				}
			}
			let t399: R<8> = lo(x29_28);
			let t400 = x17 + cat_w(t399, Z8);
			sta_u32(t400, t365, x56);
		}
		i69f5de72baf24582(l, lid0, t47);
		let t401 = t47 & live;
		x27 = x27.wrapping_add(x10);
	}
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i4b09f1674e15d1ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 2])))))));
	return res;
}

/// `consolidate_segments_items_n`.
pub(super) unsafe fn i4b1967edc5600c43(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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
	res = x6_36;
	return res;
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn i4b5e6080fff9eaa6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i82db172713f8779d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
pub(super) unsafe fn i4beaff460365082e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = Z8;
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(24u64);
		let t7 = lda_u32(t6, live);
		let t8 = splat(x4);
		let t9 = clt_r(t8, t7);
		let t10 = t9 & live;
		if !any(&t10) { break; }
		let t11 = ix_on(live, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(live, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t16: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r])));
		let t21: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		x5 = iaf48b123a28c103f(l, lid0, live, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		loop {
			let t24 = splat(x7);
			let t25 = clt_r(t24, x5);
			let t26 = t25 & x6;
			let t27 = t26 & live;
			if !any(&t27) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t31: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r])));
			let t36: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r])));
			let t37 = cat_w(t35, t36);
			let t38 = t34 + t37;
			let t39 = t38 + splat64((x7 as u64).wrapping_mul(4u64));
			let t40 = lda_u32(t39, live);
			let t41 = splat(x7);
			x6 = ceq_r(t40, t41);
			let t42 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x3 = x3 | x6;
		let t43 = ix_on(live, t1);
		let t44 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = t44;
		let t46 = splat(1u32);
		let t47 = t44 + t46;
		let t48 = words8(t1);
		stj_u32(live, t47, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 184));
		let t49: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t50: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t51 = cat_w(lo(t49), lo(t50));
		let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t51;
		let t53 = cat_w(lo(t52), hi(t52));
		let t54: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r])));
		let t55: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r])));
		let t56 = cat_w(t54, t55);
		let t57 = t53 + t56;
		sta_u32(t57, live, x5);
		let t58 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t59 = splat(8u32);
	let t60 = cle_r(x2, t59);
	let t61 = !x3;
	let t62 = t60 & t61;
	let t63 = t62 & live;
	if any(&t63) {
		x8 = 0u32;
		loop {
			let t64 = splat(x8);
			let t65 = clt_r(t64, x2);
			let t66 = t65 & live;
			if !any(&t66) { break; }
			let t67 = ix_on(live, t1);
			let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
			let t69: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t70: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t71 = cat_w(lo(t69), lo(t70));
			let t72 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t71;
			let t73 = cat_w(lo(t72), hi(t72));
			let t74: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t68[r])));
			let t75: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t68[r])));
			let t76 = cat_w(t74, t75);
			let t77 = t73 + t76;
			let t78 = t77 + splat64((x8 as u64).wrapping_mul(4u64));
			let t79 = splat(x8);
			sta_u32(t78, live, t79);
			let t80 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t81 = ix_on(live, t1);
		let t82 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t81, 184);
		let t83 = t82;
		let t84 = splat(1u32);
		let t85 = t82 + t84;
		let t86 = words8(t1);
		stj_u32(live, t85, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 184));
		let t87: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t88: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t83[r])));
		let t93: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t83[r])));
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		sta_u32(t95, live, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i4bec2c9cc44957da(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i3b9fa9138b276598(l, lid0, live, x0, x1, x2);
	let t0 = ic54daf24a686cd11(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64_n((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = addrs_w_n(t2, live);
	let t4 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
	res = if09668606600aa7b(l, lid0, live, t1, t4);
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i4c296305b58340b9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i85332921cb7fad76(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i4c4ae921d2e5a9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `doc_of`.
pub(super) unsafe fn i4c85675332523968(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = i14dcb7a8e787edf1(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = id8ae0fef815d7d2c(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn i4c99a37042755def(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z16; 26];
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
	let t1 = x0 + x4;
	x7 = lda_u32(t1, live);
	x8 = cat_w(lo(x5), Z8);
	x9 = cat_w(lo(x6), Z8);
	let t2: R<8> = lo(x8);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<8> = lo(t4);
	x10 = shrv64(x9, t5);
	x11 = x10 + splat64(1u64);
	let t6 = ia50f8f01f1558ab1(l, lid0, live, x11);
	x12 = cat_w(lo(t6), Z8);
	x13 = splat64(63u64) - x12;
	x14 = 1u64;
	let t7: R<8> = lo(x13);
	let t8 = t7 & t3;
	let t9: R<8> = lo(t8);
	x15 = shlv64(splat64(x14), t9);
	x16 = x15 + splat64(18446744073709551615u64);
	let t10: R<8> = lo(x8);
	let t11 = t10 & t3;
	let t12: R<8> = lo(t11);
	x17 = shlv64(x16, t12);
	x18 = x9 - x17;
	x19 = x8 + x13;
	x20 = x19 + splat64(18446744073709551614u64);
	let t13: R<8> = lo(x20);
	let t14 = t13 & t3;
	let t15: R<8> = lo(t14);
	x21 = shrv64(x18, t15);
	x22 = shl64(x13, 2u64 as u32);
	x23 = x22 + x21;
	let t16: R<8> = lo(x20);
	let t17 = t16 & t3;
	let t18: R<8> = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = x24 + splat64(18446744073709551615u64);
	x26 = x18 & x25;
	x27 = shl64(x23, 3u64 as u32);
	x28 = x4 + x27;
	let t19 = x28 + splat64(8u64);
	let t20 = x0 + t19;
	x29 = lda_u64(t20, live);
	x30 = x4 + x29;
	x31 = cat_w(lo(x7), Z8);
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn i4d3c26b3584a6941(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t18 = splat(u32::MAX);
	let t19 = n32(t18, 0);
	let t20 = if any_n(&t19) { ifa34a76351e5b729(l, lid0, t19, n64(t16, 0), n32(t17, 0)) } else { Z4 };
	let t21 = n32(t18, 1);
	let t22 = if any_n(&t21) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t21, n64(t16, 1), n32(t17, 1)) } else { Z4 };
	let t23 = n32(t18, 2);
	let t24 = if any_n(&t23) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t23, n64(t16, 2), n32(t17, 2)) } else { Z4 };
	let t25 = n32(t18, 3);
	let t26 = if any_n(&t25) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t25, n64(t16, 3), n32(t17, 3)) } else { Z4 };
	x16 = j64([t20, t22, t24, t26]);
	let t27 = addrs_w(x16, splat(u32::MAX));
	let t28 = splat64(arg0 as usize as u64);
	let t29 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t30 = splat(u32::MAX);
	let t31 = n32(t30, 0);
	let t32 = if any_n(&t31) { ifa34a76351e5b729(l, lid0, t31, n64(t28, 0), n32(t29, 0)) } else { Z4 };
	let t33 = n32(t30, 1);
	let t34 = if any_n(&t33) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t33, n64(t28, 1), n32(t29, 1)) } else { Z4 };
	let t35 = n32(t30, 2);
	let t36 = if any_n(&t35) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t35, n64(t28, 2), n32(t29, 2)) } else { Z4 };
	let t37 = n32(t30, 3);
	let t38 = if any_n(&t37) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t37, n64(t28, 3), n32(t29, 3)) } else { Z4 };
	x17 = j64([t32, t34, t36, t38]);
	let t39 = addrs_w(x17, splat(u32::MAX));
	x18 = x15_0 as u32;
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	let t40 = splat(u32::MAX);
	let t41 = n32(t40, 0);
	let t42 = if any_n(&t41) { Some(i1608a8c6d9e8461e(l, lid0, t41, arg0, x18)) } else { None };
	let t43 = n32(t40, 1);
	let t44 = if any_n(&t43) { Some(i1608a8c6d9e8461e(l, lid0.wrapping_add(8u32), t43, arg0, x18)) } else { None };
	let t45 = n32(t40, 2);
	let t46 = if any_n(&t45) { Some(i1608a8c6d9e8461e(l, lid0.wrapping_add(16u32), t45, arg0, x18)) } else { None };
	let t47 = n32(t40, 3);
	let t48 = if any_n(&t47) { Some(i1608a8c6d9e8461e(l, lid0.wrapping_add(24u32), t47, arg0, x18)) } else { None };
	x22 = t42.or(t44).or(t46).or(t48).unwrap();
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..32 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t49 = iota(0u32);
		let t50 = words8(t49);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t50[j] as usize * 12));
		let t51 = words8(t49);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t51[j] as usize * 12));
		let t52 = words8(t49);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t52[j] as usize * 12));
		x25 = t0;
		let t53 = iota(x23);
		let t54 = splat(x22);
		let t55 = clt_r(t53, t54);
		let mut t56: R<8> = t55;
		if any(&t55) {
			let t57 = splat64(arg0 as usize as u64);
			let t58 = splat(x18);
			let t59 = n32(t55, 0);
			let t60 = if any_n(&t59) { i7d9b564922eb8dc4(l, lid0, t59, n64(t57, 0), n32(t58, 0), n32(t53, 0)) } else { Z2 };
			let t61 = n32(t55, 1);
			let t62 = if any_n(&t61) { i7d9b564922eb8dc4(l, lid0.wrapping_add(8u32), t61, n64(t57, 1), n32(t58, 1), n32(t53, 1)) } else { Z2 };
			let t63 = n32(t55, 2);
			let t64 = if any_n(&t63) { i7d9b564922eb8dc4(l, lid0.wrapping_add(16u32), t63, n64(t57, 2), n32(t58, 2), n32(t53, 2)) } else { Z2 };
			let t65 = n32(t55, 3);
			let t66 = if any_n(&t65) { i7d9b564922eb8dc4(l, lid0.wrapping_add(24u32), t65, n64(t57, 3), n32(t58, 3), n32(t53, 3)) } else { Z2 };
			let t67 = j32([t60, t62, t64, t66]);
			t56 = bsl_r(t55, t67, t56);
		}
		x26 = t56;
		if any(&x26) {
			let mut t68 = [0u8; 40];
			(t68.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t68.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t68.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t68.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t68.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t68.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t68.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t68.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t68.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t69 = t68.as_ptr();
			let t70 = x24.as_mut_ptr() as *const u8;
			let t71 = n32(x26, 0);
			let t72 = if any_n(&t71) { ia1d3e9a9a1596dd3(l, lid0, t71, arg0, t69, n32(t53, 0), t70, 0u32) } else { Z2 };
			let t73 = n32(x26, 1);
			let t74 = if any_n(&t73) { ia1d3e9a9a1596dd3(l, lid0.wrapping_add(8u32), t73, arg0, t69, n32(t53, 1), t70, 0u32.wrapping_add(8u32)) } else { Z2 };
			let t75 = n32(x26, 2);
			let t76 = if any_n(&t75) { ia1d3e9a9a1596dd3(l, lid0.wrapping_add(16u32), t75, arg0, t69, n32(t53, 2), t70, 0u32.wrapping_add(16u32)) } else { Z2 };
			let t77 = n32(x26, 3);
			let t78 = if any_n(&t77) { ia1d3e9a9a1596dd3(l, lid0.wrapping_add(24u32), t77, arg0, t69, n32(t53, 3), t70, 0u32.wrapping_add(24u32)) } else { Z2 };
			let t79 = j32([t72, t74, t76, t78]);
			x25 = bsl_r(x26, t79, x25);
		}
		let t80 = splat(1u32);
		let t81 = x25 & t80;
		let t82: R<8> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t83 = t82 & t80;
		let t84 = t81 + t83;
		let t85: R<8> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
		let t86 = t85 & t80;
		x27 = t84 + t86;
		let t87 = splat(3u32);
		let t88 = x25 & t87;
		let t89 = cne_r(t88, t87);
		x28 = x26 & t89;
		let t90 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t90.as_ptr() as *const u8) as *const u8, t49, 8);
		x29_4 = ld_u32((t90.as_ptr() as *const u8).wrapping_add(4) as *const u8, t49, 8);
		let mut t91 = Z8;
		let t92 = !x28;
		{
			t91 = bsl_r(x28, t80, t91);
		}
		{
			t91 = bsl_r(t92, t0, t91);
		}
		let t93 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t91, x9, x10, arg8);
		x30_0 = ld_u32((t93.as_ptr() as *const u8) as *const u8, t49, 8);
		x30_4 = ld_u32((t93.as_ptr() as *const u8).wrapping_add(4) as *const u8, t49, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			if !(x31 < 3u32) { break; }
			let t94: R<8> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))));
			let t95 = t94 & t80;
			let t96 = cne_r(t95, t0);
			if any(&t96) {
				let t97 = x19 + x29_0;
				let t98 = x32;
				x32 = x32 - t96;
				let t99 = t97 + t98;
				let t100 = ix_on(t96, t49);
				let t101 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t100, 12);
				let t102 = cat_w(lo(t101), Z8);
				let t103 = n32(t96, 0);
				if any_n(&t103) { i1d47310ff8bf585e(l, lid0, t103, n64(x16, 0), n32(t99, 0), n64(t102, 0)); }
				let t104 = n32(t96, 1);
				if any_n(&t104) { i1d47310ff8bf585e(l, lid0.wrapping_add(8u32), t104, n64(x16, 1), n32(t99, 1), n64(t102, 1)); }
				let t105 = n32(t96, 2);
				if any_n(&t105) { i1d47310ff8bf585e(l, lid0.wrapping_add(16u32), t105, n64(x16, 2), n32(t99, 2), n64(t102, 2)); }
				let t106 = n32(t96, 3);
				if any_n(&t106) { i1d47310ff8bf585e(l, lid0.wrapping_add(24u32), t106, n64(x16, 3), n32(t99, 3), n64(t102, 3)); }
			}
			let t107 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t108 = x20 + x30_0;
			let t109 = splat64(arg0 as usize as u64);
			let t110 = splat(x18);
			let t111 = splat(x15_20);
			let t112 = n32(x28, 0);
			let t113 = if any_n(&t112) { idfcb48ff7d8e4552(l, lid0, t112, n64(t109, 0), n32(t110, 0), n32(t53, 0), n32(t111, 0)) } else { Z4 };
			let t114 = n32(x28, 1);
			let t115 = if any_n(&t114) { idfcb48ff7d8e4552(l, lid0.wrapping_add(8u32), t114, n64(t109, 1), n32(t110, 1), n32(t53, 1), n32(t111, 1)) } else { Z4 };
			let t116 = n32(x28, 2);
			let t117 = if any_n(&t116) { idfcb48ff7d8e4552(l, lid0.wrapping_add(16u32), t116, n64(t109, 2), n32(t110, 2), n32(t53, 2), n32(t111, 2)) } else { Z4 };
			let t118 = n32(x28, 3);
			let t119 = if any_n(&t118) { idfcb48ff7d8e4552(l, lid0.wrapping_add(24u32), t118, n64(t109, 3), n32(t110, 3), n32(t53, 3), n32(t111, 3)) } else { Z4 };
			let t120 = j64([t113, t115, t117, t119]);
			let t121 = n32(x28, 0);
			if any_n(&t121) { i1d47310ff8bf585e(l, lid0, t121, n64(x17, 0), n32(t108, 0), n64(t120, 0)); }
			let t122 = n32(x28, 1);
			if any_n(&t122) { i1d47310ff8bf585e(l, lid0.wrapping_add(8u32), t122, n64(x17, 1), n32(t108, 1), n64(t120, 1)); }
			let t123 = n32(x28, 2);
			if any_n(&t123) { i1d47310ff8bf585e(l, lid0.wrapping_add(16u32), t123, n64(x17, 2), n32(t108, 2), n64(t120, 2)); }
			let t124 = n32(x28, 3);
			if any_n(&t124) { i1d47310ff8bf585e(l, lid0.wrapping_add(24u32), t124, n64(x17, 3), n32(t108, 3), n64(t120, 3)); }
		}
		x19 = x19 + x29_4;
		x20 = x20 + x30_4;
		x21 = x21.wrapping_add(x10);
	}
	ibee3cd598e607d4b(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t125 = iota(x9);
		let t126 = cne_r(t125, t0);
		let t127 = live & t126;
		{
			live = live & !t127;
		}
		if any(&live) {
			let t128 = n32(live, 0);
			let t129 = if any_n(&t128) { i3ea48c9849dcaf3c(l, lid0, t128, n64(x16, 0), n32(x19, 0)) } else { Z2 };
			let t130 = n32(live, 1);
			let t131 = if any_n(&t130) { i3ea48c9849dcaf3c(l, lid0.wrapping_add(8u32), t130, n64(x16, 1), n32(x19, 1)) } else { Z2 };
			let t132 = n32(live, 2);
			let t133 = if any_n(&t132) { i3ea48c9849dcaf3c(l, lid0.wrapping_add(16u32), t132, n64(x16, 2), n32(x19, 2)) } else { Z2 };
			let t134 = n32(live, 3);
			let t135 = if any_n(&t134) { i3ea48c9849dcaf3c(l, lid0.wrapping_add(24u32), t134, n64(x16, 3), n32(x19, 3)) } else { Z2 };
			let t136 = j32([t129, t131, t133, t135]);
			let t137 = n32(live, 0);
			let t138 = if any_n(&t137) { i3ea48c9849dcaf3c(l, lid0, t137, n64(x17, 0), n32(x20, 0)) } else { Z2 };
			let t139 = n32(live, 1);
			let t140 = if any_n(&t139) { i3ea48c9849dcaf3c(l, lid0.wrapping_add(8u32), t139, n64(x17, 1), n32(x20, 1)) } else { Z2 };
			let t141 = n32(live, 2);
			let t142 = if any_n(&t141) { i3ea48c9849dcaf3c(l, lid0.wrapping_add(16u32), t141, n64(x17, 2), n32(x20, 2)) } else { Z2 };
			let t143 = n32(live, 3);
			let t144 = if any_n(&t143) { i3ea48c9849dcaf3c(l, lid0.wrapping_add(24u32), t143, n64(x17, 3), n32(x20, 3)) } else { Z2 };
			let t145 = j32([t138, t140, t142, t144]);
		}
	}
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn i4d44ce1c9aa06ea5(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i6b6a5ac38f437ec8(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_size`.
pub(super) unsafe fn i4d934c5f2fed3dbd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i65b5a0c1d9d3e275(l, lid0, live, x0, x1, x2);
	let t0 = splat_n(1u32);
	let t1 = lo_n(x3) & t0;
	let t2 = ne64_n(cat_w_n(t1, Z2), splat64_n(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any_n(&t5) {
		let t6 = shr64_n(x3, 1u64 as u32);
		let t7: R<2> = lo_n(t6);
		let t8: R<2>;
		let t9 = bits_n(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat_n(t10[j]);
				let t14 = i5e81ecd502428075(l, lid0, splat_n(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

