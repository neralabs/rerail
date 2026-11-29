//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_open_inner`.
pub(super) unsafe fn i6a4dd10c6f598854(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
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
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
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
	ib509071126ef2f90(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = !t27;
	let mut t29: R<8> = t27;
	if any(&t28) {
		let t30 = i3a9ca5f6474f16e3(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i14dcb7a8e787edf1(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = i4beaff460365082e(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = if641a39680684fdd(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = t38 * t39;
		let t41 = i23ab1fbdaf8fc6fa(l, lid0, live, t33, t35, t40);
		i07cb332edfcc78fe(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 2u32, arg5);
		let t42 = iac1e5aade7120a4a(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i1defd55ba1c63eef(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			i45940d78d953d26a(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `ix_place_pass`.
pub(super) unsafe fn i6a937f494cf012cd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = splat_n(x2);
	x8 = i0902f18352205842(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat_n(x2);
	x9 = i397e4d1c91686893(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat_n(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo_n(t4);
	let t6 = x3 + cat_w_n(t5, Z2);
	let t7 = addrs_w_n(t6, live);
	let t8 = ldj_u32_n(|j| (t7[j] as *const u8) as *const u8);
	let t9 = x1 + splat64_n(x2 as u64);
	let t10 = addrs_w_n(t9, live);
	let t11 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t12 = i7393b31faad77440(l, lid0, live, x0b, x0i, x3, x8, x6, t11, x7);
	let t13 = t2 * t12;
	let t14 = x9 + t13;
	let t15: R<2> = lo_n(t14);
	let t16 = x3 + cat_w_n(t15, Z2);
	sta_u32_n(t16, live, t8);
}

/// `clif_t_ld`.
pub(super) unsafe fn i6b6a5ac38f437ec8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0: R<8> = lo(x1);
	let t1: R<8> = lo(x2);
	let t2 = cat_w(t0, Z8) + cat_w(t1, Z8);
	x4 = i8340bdf82868be66(l, lid0, live, x0, t2, x3);
	let t3: R<16>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = i4fd259b310b6c096(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `phase_ixplace`.
pub(super) unsafe fn i6b8982f00ac6e1b4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x2i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	x7 = i5933340d865e3407(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = id524327782914069(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = live & t7;
	{
		live = live & !t8;
	}
	if any_n(&live) {
		let t9 = iota_n(x1i);
		let t10 = ix_on_n(live, t9);
		let t11 = ld_u64_n(x1b as *const u8, t10, 40);
		let t12 = splat_n(4u32);
		let t13 = t12 * x4;
		let t14 = x3 + t13;
		let t15: R<2> = lo_n(t14);
		let t16 = t11 + cat_w_n(t15, Z2);
		let t17 = addrs_w_n(t16, live);
		x8 = ldj_u32_n(|j| (t17[j] as *const u8) as *const u8);
		let t18 = ix_on_n(live, t0);
		let t19 = ld_u32_n(x2b.wrapping_add(192u64 as usize) as *const u8, t18, 200);
		let t20 = ix_on_n(live, t0);
		let t21 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t20, 200);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t22x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t22y.as_mut_ptr().add(4 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<2> = R([vld1q_u32(t22x.as_ptr().add(0)), vld1q_u32(t22x.as_ptr().add(4))]);
		let t24 = t19 + t23;
		let t25 = splat_n(40u32);
		let t26 = x7 + t25;
		let t27 = ie7218ad1dca5d62b(l, lid0, live, x0, t26, 4u32);
		let t28 = t12 * x6;
		let t29 = t27 + t28;
		let t30: R<2> = lo_n(t29);
		let t31 = x0 + cat_w_n(t30, Z2);
		sta_u32_n(t31, live, t24);
		let t32 = ix_on_n(live, t9);
		let t33 = ld_u64_n(x1b as *const u8, t32, 40);
		let t34 = ix_on_n(live, t9);
		let t35 = ld_u32_n(x1b.wrapping_add(20u64 as usize) as *const u8, t34, 40);
		let t36 = splat_n(8u32);
		let t37 = t36 * x8;
		let t38 = t35 + t37;
		let t39: R<2> = lo_n(t38);
		let t40 = t33 + cat_w_n(t39, Z2);
		let t41 = addrs_w_n(t40, live);
		let t42 = ldj_u64_n(|j| (t41[j] as *const u8) as *const u8);
		let t43 = shr64_n(t42, 32u64 as u32);
		let t44: R<2> = lo_n(t43);
		let t45 = splat_n(!1u32);
		let t46 = t44 & t45;
		let t47 = splat_n(48u32);
		let t48 = x7 + t47;
		let t49 = ie7218ad1dca5d62b(l, lid0, live, x0, t48, 4u32);
		let t50 = t12 * x6;
		let t51 = t49 + t50;
		let t52: R<2> = lo_n(t51);
		let t53 = x0 + cat_w_n(t52, Z2);
		sta_u32_n(t53, live, t46);
	}
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn i6bdc79a8fd69021b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<16> {
	let [mut x3, mut x4] = [Z8; 2];
	let mut live = k;
	let mut res = Z16;
	x3 = i22b455d85a3bd4a2(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i113c7bc341762bfa(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i3da65023e93e3119(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `state_live`.
pub(super) unsafe fn i6c1d30436609d99f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i91dea9df39a89793(l, lid0, live, x0, x1, x2);
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = iaf29fa530fc3ee75(l, lid0, live, x0, x3);
		x4 = icd0f4627a45f9b58(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any_n(&t5) { break; }
			let t7 = iaf29fa530fc3ee75(l, lid0, t5, x0, x5);
			let t8 = ia12724bd97b04020(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any_n(&t11) {
				let t12 = iota_n(0u32);
				let t13 = ix_on_n(t11, t12);
				x5 = ld_u32_n((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any_n(&live) {
			let t15 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn i6df16bbd08c1b199(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i34ab38ff44790e81(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = i1348b056dcf720ef(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = n32(live, 0);
	let t2 = if any_n(&t1) { i5e81ecd502428075(l, lid0, t1, n32(t0, 0), n32(x3, 0)) } else { Z2 };
	let t3 = n32(live, 1);
	let t4 = if any_n(&t3) { i5e81ecd502428075(l, lid0.wrapping_add(8u32), t3, n32(t0, 1), n32(x3, 1)) } else { Z2 };
	let t5 = n32(live, 2);
	let t6 = if any_n(&t5) { i5e81ecd502428075(l, lid0.wrapping_add(16u32), t5, n32(t0, 2), n32(x3, 2)) } else { Z2 };
	let t7 = n32(live, 3);
	let t8 = if any_n(&t7) { i5e81ecd502428075(l, lid0.wrapping_add(24u32), t7, n32(t0, 3), n32(x3, 3)) } else { Z2 };
	let t9 = j32([t2, t4, t6, t8]);
	let t10 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t11 = *((*x1)[t10 / 8].as_mut_ptr().add((t10 % 8 / 4) * 8) as *mut R<8>);
	let t12 = n32(live, 0);
	let t13 = if any_n(&t12) { if09668606600aa7b(l, lid0, t12, n32(t9, 0), n32(t11, 0)) } else { Z2 };
	let t14 = n32(live, 1);
	let t15 = if any_n(&t14) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t14, n32(t9, 1), n32(t11, 1)) } else { Z2 };
	let t16 = n32(live, 2);
	let t17 = if any_n(&t16) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t16, n32(t9, 2), n32(t11, 2)) } else { Z2 };
	let t18 = n32(live, 3);
	let t19 = if any_n(&t18) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t18, n32(t9, 3), n32(t11, 3)) } else { Z2 };
	res = j32([t13, t15, t17, t19]);
	return res;
}

/// `merge_sketch_items_n`.
pub(super) unsafe fn i6e00656adfc2412e(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t16: R<8>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 32];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = splat(u32::MAX);
				let t22 = n32(t21, 0);
				let t23 = if any_n(&t22) { Some(id7121e03412e77d3(l, lid0, t22, t20)) } else { None };
				let t24 = n32(t21, 1);
				let t25 = if any_n(&t24) { Some(id7121e03412e77d3(l, lid0.wrapping_add(8u32), t24, t20)) } else { None };
				let t26 = n32(t21, 2);
				let t27 = if any_n(&t26) { Some(id7121e03412e77d3(l, lid0.wrapping_add(16u32), t26, t20)) } else { None };
				let t28 = n32(t21, 3);
				let t29 = if any_n(&t28) { Some(id7121e03412e77d3(l, lid0.wrapping_add(24u32), t28, t20)) } else { None };
				let t30 = t23.or(t25).or(t27).or(t29).unwrap();
				t18[j] = t30;
			}
			t16 = regs8(t18);
		} else {
			t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn i6e1b300884578674(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ib158490b28c2bd72(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `delta_wide`.
#[inline]
pub(super) unsafe fn i6f3c502abd002b5b(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any_n(&live) { return res; }
	res = arg5.wrapping_add((a0.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `merge_xpasses_more`.
pub(super) unsafe fn i6f678c3d83f89a3e(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z8; 2];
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
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i52a33c8f4bf24118(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = id97c268fb67d6501(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i4beaff460365082e(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = if641a39680684fdd(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = t21 * t22;
	let t24 = splat(32u32);
	x10 = id97c268fb67d6501(l, lid0, live, t18, t24, t23);
	res = x9 | x10;
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i6f70ea0d2e21d859(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64_n(t2, splat64_n(0u64));
	let t4 = live & t3;
	if any_n(&t4) {
		let t5 = ix_on_n(t4, t0);
		let t6 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = iaa1c51b1d8182353(l, lid0, t4, t6, x1);
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any_n(&live) {
		let t8 = ib9ca377d109d2ecc(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let mut t9 = Z2;
		let t10 = live & x3;
		let t11 = live & !x3;
		{
			let t12 = splat_n((-1i32) as u32);
			t9 = bsl_r(t10, t12, t9);
		}
		{
			let t13 = splat_n(1i32 as u32);
			t9 = bsl_r(t11, t13, t9);
		}
		res = bsl_r(live, t9, res);
		live = live & !live;
	}
	res
}

/// `cache_sizes`.
pub(super) unsafe fn i6f8520c9be82aea5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = [[0u8; 16]; 8];
	let mut live = k;
	let mut res = Z2;
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = Z2;
	let t2 = iota_n(0u32);
	let t3 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r])));
	let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r])));
	let t9 = cat_w_n(t7, t8);
	let t10 = splat64_n((x2.as_mut_ptr() as *const u8) as usize as u64) + t9;
	let t11 = cat_w_n(lo_n(t10), hi_n(t10));
	res = i1d015bc82023249c(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i6f8a915f5dd1c2d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = splat_n(x2);
	x8 = i0902f18352205842(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat_n(x2);
	x9 = i397e4d1c91686893(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat_n(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo_n(t4);
	let t6 = x3 + cat_w_n(t5, Z2);
	let t7 = addrs_w_n(t6, live);
	let t8 = ldj_u32_n(|j| (t7[j] as *const u8) as *const u8);
	let t9 = x1 + splat64_n(x2 as u64);
	let t10 = addrs_w_n(t9, live);
	let t11 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t12 = iee631bfa5d214a76(l, lid0, live, x0b, x0i, x3, x8, x6, t11, x7);
	let t13 = t2 * t12;
	let t14 = x9 + t13;
	let t15: R<2> = lo_n(t14);
	let t16 = x3 + cat_w_n(t15, Z2);
	sta_u32_n(t16, live, t8);
}

/// `rr_text`.
pub(super) unsafe fn i6f93927096f2b942(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any_n(&live) { return res; }
	x2_0 = splat64_n((0usize as *const u8) as usize as u64);
	let t0 = addrs_w_n(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w_n(x0, live);
	x2_0 = ldj_u64_n(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w_n(x2_0, live);
	let t4 = x0 + splat64_n(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64_n(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i8d982acb6dbc7538(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64_n(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64_n(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64_n(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i5a7a3d9bc4d2314c(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn i6faf95624718c2a6(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i6fbd07311e2316ee(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w_n(lo_n(t1), lo_n(t2));
	let t4 = splat64_n(x0b as usize as u64) + t3;
	let t5 = cat_w_n(lo_n(t4), hi_n(t4));
	x4 = if2ba0d206ce747d8(l, lid0, live, t5, x1, 7u32);
	let t6 = splat_n(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any_n(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t10 = splat_n(3u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
			t9 = t9 & live;
			if any_n(&t9) {
				let t11 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = t9 & t11;
			}
			if !any_n(&t9) { break; }
		}
	}
	if any_n(&live) {
		let t12 = idcdfaae6f122a1f2(l, lid0, live, x0b, x0i, x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w_n(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `room_add`.
pub(super) unsafe fn i7098ee08ff76caef(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: &mut [R<16>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = n32(live, 0);
	let t1 = if any_n(&t0) { i6f8520c9be82aea5(l, lid0, t0, n64(x0, 0), n32(x1, 0)) } else { Z2 };
	let t2 = n32(live, 1);
	let t3 = if any_n(&t2) { i6f8520c9be82aea5(l, lid0.wrapping_add(8u32), t2, n64(x0, 1), n32(x1, 1)) } else { Z2 };
	let t4 = n32(live, 2);
	let t5 = if any_n(&t4) { i6f8520c9be82aea5(l, lid0.wrapping_add(16u32), t4, n64(x0, 2), n32(x1, 2)) } else { Z2 };
	let t6 = n32(live, 3);
	let t7 = if any_n(&t6) { i6f8520c9be82aea5(l, lid0.wrapping_add(24u32), t6, n64(x0, 3), n32(x1, 3)) } else { Z2 };
	x3 = j32([t1, t3, t5, t7]);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(x3, t8);
	let t10 = live & t9;
	{
		live = live & !t10;
	}
	if any(&live) {
		x4 = 0u32;
		let t11 = splat(24u32);
		let t12 = x3 + t11;
		let t13: R<8> = lo(t12);
		let t14 = x0 + cat_w(t13, Z8);
		x5 = lda_u32(t14, live);
		let mut t15 = live;
		loop {
			let t16 = splat(x4);
			let t17 = clt_r(t16, x5);
			let t18 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t19 = t17 & t18;
			t15 = t15 & t19;
			if !any(&t15) { break; }
			let t20 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
			let t21 = splat(32u32);
			let t22 = x3 + t21;
			let t23 = splat(4u32.wrapping_mul(x4));
			let t24 = t22 + t23;
			let t25: R<8> = lo(t24);
			let t26 = x0 + cat_w(t25, Z8);
			let t27 = lda_u32(t26, t15);
			let t28: R<8> = lo(t27);
			let t29 = (*x2)[t20] + cat_w(t28, Z8);
			(*x2)[t20] = bsl_w(t15, t29, (*x2)[t20]);
			let t30 = t15 & live;
			let t31 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `part_of`.
pub(super) unsafe fn i71967ff861334fdc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64_n(4u64);
	let t4 = addrs_w_n(t3, live);
	x3 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t5 = splat_n(4294967295u32);
	let t6 = ceq_r(x3, t5);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		let t10 = splat64_n(0i64 as u64);
		t7 = bsl_w_n(t8, t10, t7);
	}
	if any_n(&t9) {
		let t11 = iota_n(x1i);
		let t12 = ix_on_n(t9, t11);
		let t13 = ld_u64_n(x1b as *const u8, t12, 64);
		let t14 = ix_on_n(t9, t11);
		let t15 = ld_u32_n(x1b.wrapping_add(36u64 as usize) as *const u8, t14, 64);
		let t16 = splat_n(4u32);
		let t17 = t16 * x2;
		let t18 = t15 + t17;
		let t19: R<2> = lo_n(t18);
		let t20 = t13 + cat_w_n(t19, Z2);
		let t21 = addrs_w_n(t20, t9);
		let t22 = ldj_u32_n(|j| (t21[j] as *const u8) as *const u8);
		let t23 = if3721bed1aeb5b8f(l, lid0, t9, x0b, x0i, t22, x3);
		t7 = bsl_w_n(t9, t23, t7);
	}
	res = t7;
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i71a6b2096f14a057(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 8])))))));
	return res;
}

/// `replaced_one`.
pub(super) unsafe fn i71d4a12f6383dcb0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<4>, x3: R<2>, x4: u32, x5: u32, x6: R<4>, x7: R<2>) -> R<2> {
	let mut x8 = [[0u8; 112]; 8];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iaa1c51b1d8182353(l, lid0, live, x2, x3);
	let t1 = splat_n(0i32 as u32);
	let t2: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r]))));
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any_n(&live) {
		let t5 = Z2;
		let t6 = i64ca4bf1e36de82e(l, lid0, live, x2, x3, t5);
		let t7 = if12dd258eb9f1f5e(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words2(live);
		for j in 0..8 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota_n(0u32);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w_n(lo_n(t10), lo_n(t11));
		let t13 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t12;
		let t14 = cat_w_n(lo_n(t13), hi_n(t13));
		x9 = i79d6bd3ec0d1d6ef(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat_n(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = t15 & t17;
			if !any_n(&t15) { break; }
			let t18 = i286350d43f8adefe(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, t5, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
			let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
			let t23 = cat_w_n(lo_n(t21), lo_n(t22));
			let t24 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t23;
			let t25 = cat_w_n(lo_n(t24), hi_n(t24));
			x9 = i79d6bd3ec0d1d6ef(l, lid0, t20, t25);
			t15 = t15 & live;
		}
		if any_n(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i64ca4bf1e36de82e(l, lid0, live, x2, x3, t5);
				let t27 = if12dd258eb9f1f5e(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words2(live);
				for j in 0..8 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
				let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
				let t31 = cat_w_n(lo_n(t29), lo_n(t30));
				let t32 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t31;
				let t33 = cat_w_n(lo_n(t32), hi_n(t32));
				x11 = i79d6bd3ec0d1d6ef(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat_n(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = t34 & t36;
					if !any_n(&t34) { break; }
					let t37 = i286350d43f8adefe(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = t34 & t37;
					if any_n(&t38) {
						let t39 = ne64_n(x6, splat64_n(0u64));
						let t40 = t39 & t38;
						if any_n(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = x7 + x10;
								let t42 = splat64_n(arg0 as usize as u64);
								let t43 = splat_n(x1);
								let t44 = splat_n(x12);
								let t45 = ie6d83da4ca3fb487(l, lid0, t38, t42, t43, x11, t44);
								ib675ea44b080267e(l, lid0, t38, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = x7 + x10;
							let t48 = splat_n((-1i32) as u32);
							i5096e9f8c9a4892e(l, lid0, t38, x6, t47, t48);
						}
						let t49 = x10;
						x10 = x10 - t38;
					}
					let t50 = t34 & live;
					let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
					let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
					let t53 = cat_w_n(lo_n(t51), lo_n(t52));
					let t54 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t53;
					let t55 = cat_w_n(lo_n(t54), hi_n(t54));
					x11 = i79d6bd3ec0d1d6ef(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = i1608a8c6d9e8461e(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64_n(arg0 as usize as u64);
					let t57 = splat_n(x1);
					let t58 = splat_n(x13);
					let t59 = i6c1d30436609d99f(l, lid0, live, t56, t57, t58);
					let t60 = live & t59;
					if any_n(&t60) {
						let t61 = ne64_n(x6, splat64_n(0u64));
						let t62 = t61 & t60;
						if any_n(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = x7 + x10;
								let t64 = splat64_n(arg0 as usize as u64);
								let t65 = splat_n(x1);
								let t66 = splat_n(x13);
								let t67 = splat_n(x15);
								let t68 = ie6d83da4ca3fb487(l, lid0, t60, t64, t65, t66, t67);
								ib675ea44b080267e(l, lid0, t60, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = x7 + x10;
							let t71 = splat_n((-1i32) as u32);
							i5096e9f8c9a4892e(l, lid0, t60, x6, t70, t71);
						}
						let t72 = x10;
						x10 = x10 - t60;
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64_n(x6, splat64_n(0u64));
			let t75 = t74 & live;
			if any_n(&t75) {
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = x7 + x10;
					let t77 = splat_n(x16);
					let t78 = i64ca4bf1e36de82e(l, lid0, live, x2, x3, t77);
					ib675ea44b080267e(l, lid0, live, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = x7 + x10;
				let t81 = splat_n(1i32 as u32);
				i5096e9f8c9a4892e(l, lid0, live, x6, t80, t81);
			}
			let t82 = splat_n(1u32);
			let t83 = x10 + t82;
			res = bsl_r(live, t83, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_tg_sum`.
pub(super) unsafe fn i72356638ef934b81(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z8;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i4e60fd31b221e142(l, lid0, live, x0);
		return res;
	}
	x7 = i4e60fd31b221e142(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i69f5de72baf24582(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words8(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(32u32);
				}
				let mut t8 = words8(x8);
				t8[j] = x8_j as u32;
				x8 = regs8(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = t4 & t11;
		if !any(&t4) { break; }
		let mut t12: R<8>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4)), vld1q_u32(t13.add(8)), vld1q_u32(t13.add(12)), vld1q_u32(t13.add(16)), vld1q_u32(t13.add(20)), vld1q_u32(t13.add(24)), vld1q_u32(t13.add(28))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z8;
			let t17 = words8(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = x8 + t12;
		x8 = bsl_r(t4, t18, x8);
		let t19 = t4 & live;
		x9 = x9.wrapping_add(32u32);
	}
	x10 = i4e60fd31b221e142(l, lid0, live, x8);
	i69f5de72baf24582(l, lid0, live);
	res = x10;
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn i728ae5126f3c5327(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0: R<2> = lo_n(x1);
	let t1 = x0 + cat_w_n(t0, Z2);
	let t2 = addrs_w_n(t1, live);
	let t3 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	let t4 = cne_r(t3, x2);
	let t5 = splat_n(4u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo_n(t6);
	let t8 = x0 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	let t10 = ldj_u32_n(|j| (t9[j] as *const u8) as *const u8);
	let t11 = cne_r(t10, x3);
	let t12 = t4 | t11;
	let t13 = live & t12;
	{
		let t14 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t13, t14, res);
		live = live & !t13;
	}
	if any_n(&live) {
		x5 = 0u32;
		let mut t15 = live;
		loop {
			let t16 = splat_n(x5);
			let t17 = clt_r(t16, x3);
			t15 = t15 & t17;
			if !any_n(&t15) { break; }
			let t18 = i8ac7905fbc8f6ba6(l, lid0, t15, x0, x1, x5);
			let t19 = x4 + splat64_n((x5 as u64).wrapping_mul(4u64));
			let t20 = addrs_w_n(t19, t15);
			let t21 = ldj_u32_n(|j| (t20[j] as *const u8) as *const u8);
			let t22 = cne_r(t18, t21);
			let t23 = t15 & t22;
			{
				let t24 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t23, t24, res);
				live = live & !t23;
			}
			let t25 = t15 & live;
			let t26 = x5;
			x5 = x5.wrapping_add(1u32);
			t15 = t15 & live;
		}
		if any_n(&live) {
			let t27 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_passes_items_n`.
pub(super) unsafe fn i729803cf1fbf4178(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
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
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = ia844d1631f17b13c(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn i72b4c9763a3b185c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on_n(live, t14);
		let t28 = ld_u32_n((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iec4d307925780fa8(l, lid0, live, t23, t25, t30);
		let t32 = ix_on_n(live, t14);
		let t33 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = t33 + splat64_n(20u64);
		let t35 = addrs_w_n(t34, live);
		let t36 = ldj_u32_n(|j| (t35[j] as *const u8) as *const u8);
		let t37 = clt_r(x9, t36);
		let t38 = live & t37;
		if any_n(&t38) {
			i3967a42e58150568(l, lid0, t38, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t39 = i664ac232a0ea22b6(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any_n(&t41) {
			let t42 = ix_on_n(t41, t14);
			let t43 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on_n(t41, t14);
			let t45 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t44, 64);
			let t46 = ic58ec1d10c6dd736(l, lid0, t41, t17.as_ptr() as *const u8, 0u32);
			let t47 = i664ac232a0ea22b6(l, lid0, t41, t17.as_ptr() as *const u8, 0u32);
			let t48 = i608e53cc518809b9(l, lid0, t41, t46.as_ptr() as *const u8, 0u32, t47, x9);
			let t49 = splat_n(4u32);
			let t50 = t49 * t48;
			let t51 = t45 + t50;
			let t52: R<2> = lo_n(t51);
			let t53 = t43 + cat_w_n(t52, Z2);
			sta_u32_n(t53, t41, x9);
		}
		let t54 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t55 = ix_on_n(live, t14);
		let t56 = ld_u32_n((t54.as_ptr() as *const u8) as *const u8, t55, 184);
		let t57 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t58 = t56 * t57;
		let t59 = clt_r(x9, t58);
		let t60 = live & t59;
		if any_n(&t60) {
			let t61 = ix_on_n(t60, t14);
			let t62 = ld_u64_n((t31.as_ptr() as *const u8) as *const u8, t61, 40);
			let t63 = ix_on_n(t60, t14);
			let t64 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t63, 40);
			let t65 = ic54027f278cd81cb(l, lid0, t60, t10.as_ptr() as *const u8, 0u32, x12);
			let t66 = i8cc825221030d972(l, lid0, t60, t31.as_ptr() as *const u8, 0u32, t65.as_ptr() as *const u8, 0u32);
			let t67 = id058d267485aff29(l, lid0, t60, t10.as_ptr() as *const u8, 0u32);
			let t68 = ix_on_n(t60, t14);
			let t69 = ld_u32_n((t67.as_ptr() as *const u8) as *const u8, t68, 184);
			let t70 = if378b687cd2e3c0b(l, lid0, t60, t17.as_ptr() as *const u8, 0u32);
			let t71 = t69 * t70;
			let t72 = i637c584a7f4a764b(l, lid0, t60, t66.as_ptr() as *const u8, 0u32, t71, x9);
			let t73 = splat_n(4u32);
			let t74 = t73 * t72;
			let t75 = t64 + t74;
			let t76: R<2> = lo_n(t75);
			let t77 = t62 + cat_w_n(t76, Z2);
			sta_u32_n(t77, t60, x9);
		}
	}
}

/// `consolidate_xpasses_again_inner`.
pub(super) unsafe fn i72d34923dc12be61(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x10 = i1af1bc616ffec9dc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
								let t28 = i165b518729c8f046(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i165b518729c8f046(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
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

/// `ix_less`.
pub(super) unsafe fn i7328133c17b4ac58(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 24);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = cne_r(x3, x4);
	let t8 = live & t7;
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any_n(&live) {
		let t10 = ix_on_n(live, t0);
		let t11 = ld_u64_n(x0b as *const u8, t10, 24);
		let t12 = ix_on_n(live, t0);
		let t13 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = splat_n(8u32);
		let t15 = t14 * x1;
		let t16 = t13 + t15;
		let t17: R<2> = lo_n(t16);
		let t18 = t11 + cat_w_n(t17, Z2);
		let t19 = addrs_w_n(t18, live);
		let t20 = ldj_u64_n(|j| (t19[j] as *const u8) as *const u8);
		let t21: R<2> = lo_n(t20);
		let t22 = ix_on_n(live, t0);
		let t23 = ld_u32_n(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 24);
		x5 = t21 & t23;
		let t24 = ix_on_n(live, t0);
		let t25 = ld_u64_n(x0b as *const u8, t24, 24);
		let t26 = ix_on_n(live, t0);
		let t27 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t26, 24);
		let t28 = t14 * x2;
		let t29 = t27 + t28;
		let t30: R<2> = lo_n(t29);
		let t31 = t25 + cat_w_n(t30, Z2);
		let t32 = addrs_w_n(t31, live);
		let t33 = ldj_u64_n(|j| (t32[j] as *const u8) as *const u8);
		let t34: R<2> = lo_n(t33);
		let t35 = ix_on_n(live, t0);
		let t36 = ld_u32_n(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 24);
		x6 = t34 & t36;
		let t37 = cne_r(x5, x6);
		let t38 = live & t37;
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		if any_n(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = live & !live;
		}
	}
	res
}

/// `state_first`.
pub(super) unsafe fn i736cf565ddd64d34(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = if12dd258eb9f1f5e(l, lid0, live, arg0, x1, x2, x3);
	let t1 = iota_n(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w_n(lo_n(t2), lo_n(t3));
	let t5 = splat64_n((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w_n(lo_n(t5), hi_n(t5));
	res = i33183f364c123fd5(l, lid0, live, t6);
	return res;
}

/// `ix_place`.
pub(super) unsafe fn i7393b31faad77440(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat_n(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = x1 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x9 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = x5 - x8;
	x10 = x7 + t11;
	let t12 = x3 - x7;
	let t13 = clt_r(t12, x6);
	let mut t14 = Z2;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		t14 = bsl_r(t15, x3, t14);
	}
	{
		let t17 = x7 + x6;
		t14 = bsl_r(t16, t17, t14);
	}
	x11 = t14;
	x12 = x7;
	let mut t18 = live;
	loop {
		let t19 = clt_r(x12, x11);
		t18 = t18 & t19;
		if !any_n(&t18) { break; }
		let mut t20 = Z2;
		let t21 = ceq_r(x12, x8);
		let t22 = t18 & t21;
		if any_n(&t22) {
			t20 = t20 | t22;
		}
		let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t20[r])));
		if any_n(&t23) {
			x13 = x12;
			let t24 = x11 - x12;
			let t25 = clt_r(t24, x4);
			let mut t26 = Z2;
			let t27 = t23 & t25;
			let t28 = t23 & !t25;
			{
				t26 = bsl_r(t27, x11, t26);
			}
			{
				let t29 = x12 + x4;
				t26 = bsl_r(t28, t29, t26);
			}
			x14 = t26;
			let mut t30 = t23;
			loop {
				let t31 = clt_r(x13, x14);
				t30 = t30 & t31;
				if !any_n(&t30) { break; }
				let t32 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-1))));
				let t33 = t5 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo_n(t34);
				let t36 = x1 + cat_w_n(t35, Z2);
				let t37 = addrs_w_n(t36, t30);
				let t38 = ldj_u32_n(|j| (t37[j] as *const u8) as *const u8);
				let t39 = i7328133c17b4ac58(l, lid0, t30, x0b, x0i, t38, x9);
				let t40 = t30 & t39;
				{
					let t41 = splat_n(1u32);
					let t42 = x15 + t41;
					x13 = bsl_r(t40, t42, x13);
				}
				let t43 = t30 & !t39;
				{
					x14 = bsl_r(t43, x15, x14);
				}
			}
			let t44 = x13 - x12;
			let t45 = x10 + t44;
			x10 = bsl_r(t23, t45, x10);
		}
		let t46 = t18 & live;
		let t47 = x12 + x4;
		x12 = bsl_r(t46, t47, x12);
	}
	res = x10;
	return res;
}

/// `chunks_hold`.
pub(super) unsafe fn i73f5155e7d1d4415(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z4;
	x2 = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t0: R<2> = lo_n(x2);
	let t1 = shlv64_n(splat64_n(1u64), t0);
	let t2 = t1 - splat64_n(1u64);
	let t3: R<2> = lo_n(x1);
	let t4 = shlv64_n(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32))));
	let t6 = i2094f969ae46e035(l, lid0, live, x0, x1);
	let t7: R<2> = lo_n(t5);
	let t8 = cat_w_n(t7, Z2) * t6;
	res = t4 + t8;
	return res;
}

/// `consolidate_sketch_items_n`.
pub(super) unsafe fn i7403b19b4e364130(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t16: R<8>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 32];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = splat(u32::MAX);
				let t22 = n32(t21, 0);
				let t23 = if any_n(&t22) { Some(id7121e03412e77d3(l, lid0, t22, t20)) } else { None };
				let t24 = n32(t21, 1);
				let t25 = if any_n(&t24) { Some(id7121e03412e77d3(l, lid0.wrapping_add(8u32), t24, t20)) } else { None };
				let t26 = n32(t21, 2);
				let t27 = if any_n(&t26) { Some(id7121e03412e77d3(l, lid0.wrapping_add(16u32), t26, t20)) } else { None };
				let t28 = n32(t21, 3);
				let t29 = if any_n(&t28) { Some(id7121e03412e77d3(l, lid0.wrapping_add(24u32), t28, t20)) } else { None };
				let t30 = t23.or(t25).or(t27).or(t29).unwrap();
				t18[j] = t30;
			}
			t16 = regs8(t18);
		} else {
			t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i740e1b99fa52302b(l: &Launch, lid0: u32, x0: R<16>, x1: u32) -> R<16> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	let t0: R<8> = lo(x0);
	x2 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<8> = lo(t1);
	x3 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<8> = lo(x3);
	let t4 = shl64(cat_w(t3, Z8), 32u64 as u32);
	let t5: R<8> = lo(x2);
	res = t4 | cat_w(t5, Z8);
	return res;
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn i7459d2a85eb4ec94(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = shr64(x0, 1u64 as u32);
	let t1 = splat(1u32);
	let t2 = lo(x0) & t1;
	let t3 = splat64(0u64) - cat_w(t2, Z8);
	res = t0 ^ t3;
	return res;
}

/// `k0_pass_count_inner`.
pub(super) unsafe fn i757526ad89a6cc6d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 8];
	let mut x14 = [[0u8; 136]; 8];
	let mut x8: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x19] = [Z2; 7];
	let [mut x16, mut x17, mut x18] = [Z4; 3];
	let mut live = splat_n(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat_n(32u32);
	let t3 = x7 * t2;
	let t4 = iota_n(gid0);
	x9 = t4 - t3;
	let t5 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any_n(&t7) {
		let t9 = i5fa2641f06b4ba65(l, lid0, t7, arg5);
		let t10 = splat_n(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any_n(&live) {
		let t11 = splat_n(4294967295u32);
		x12 = t11;
		let t12 = x10.as_mut_ptr() as *const u8;
		x13 = i0d4ba4153be7d948(l, lid0, live, arg0, arg1, arg2, x9, t12, 0u32, &mut x11);
		let t13 = words2(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t14 = words2(live);
		for j in 0..8 { if t14[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t15 = iota_n(0u32);
		let t16 = words2(t15);
		stj_u32_n(live, t0, |j| ((x14.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 136));
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t18 = words2(t15);
		stj_u32_n(live, t0, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 136));
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t20 = splat64_n(0u64);
		let t21 = words2(t15);
		stj_u64_n(live, t20, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t21[j] as usize * 136));
		let t22 = splat_n(if 0i32 != 0 { 1 } else { 0 });
		let t23 = words2(t15);
		stj_u8_n(live, t22, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat_n(0i32 as u32);
		let t25 = words2(t15);
		stj_u32_n(live, t24, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t25[j] as usize * 136));
		let t26 = x10.as_mut_ptr() as *const u8;
		let t27 = x14.as_mut_ptr() as *const u8;
		x15 = i5ee75b69cf4eaec6(l, lid0, live, t26, 0u32, t27, 0u32, x13, &mut x12);
		let t28 = splat64_n(arg0 as usize as u64);
		let t29 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ifa34a76351e5b729(l, lid0, live, t28, t29);
		let t30 = addrs_w_n(x16, live);
		x17 = ia9b7177a178b9517(l, lid0, live, arg0, arg2);
		let t31 = addrs_w_n(x17, live);
		let t32 = splat64_n(arg0 as usize as u64);
		let t33 = splat_n((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = ifa34a76351e5b729(l, lid0, live, t32, t33);
		let t34 = addrs_w_n(x18, live);
		x19 = ie2bfa20544aba04b(l, lid0, live, x17);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t35 = ix_on_n(live, t15);
			let t36 = ld_u32_n((x14.as_mut_ptr() as *const u8).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *const u8, t35, 136);
			let t37 = i9ca2d59eba7ec6f2(l, lid0, live, x19);
			let t38 = splat_n(8u32);
			let t39 = t38 * x9;
			let t40 = splat_n(x20);
			let t41 = t39 + t40;
			let t42 = splat_n(4u32);
			let t43 = t42 * t41;
			let t44 = t37 + t43;
			let t45: R<2> = lo_n(t44);
			let t46 = x16 + cat_w_n(t45, Z2);
			sta_u32_n(t46, live, t36);
			let t47 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t48 = cne_r(x15, t11);
		let t49 = live & t48;
		{
			let t50 = i9ca2d59eba7ec6f2(l, lid0, t49, x19);
			let t51 = splat_n(8u32);
			let t52 = t51 * x9;
			let t53 = t52 + t0;
			let t54 = splat_n(4u32);
			let t55 = t54 * t53;
			let t56 = t50 + t55;
			let t57: R<2> = lo_n(t56);
			let t58 = x16 + cat_w_n(t57, Z2);
			sta_u32_n(t58, t49, t11);
		}
	}
}

/// `sk_label_put`.
pub(super) unsafe fn i76d9df8845de5692(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) {
	let mut x3 = Z8;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		return;
	}
	ie236cdb1b11211de(l, lid0, live, x0);
	x3 = i2949c9afe1bb9537(l, lid0, live, x0, x1);
	let t2 = x0 + splat64(18768u64);
	let t3: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t4: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t5 = cat_w(t3, t4);
	let t6 = t2 + t5;
	let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64((-1i64) as u64));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = x0 + splat64(56u64);
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = t12 + splat64(1u64);
		sta_u64(t11, live, t14);
	}
	let t15 = x0 + splat64(18768u64);
	let t16: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t17: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t18 = cat_w(t16, t17);
	let t19 = t15 + t18;
	let t20 = t19 + splat64(0u64.wrapping_mul(8u64));
	sta_u64(t20, live, x1);
	let t21 = x0 + splat64(18768u64);
	let t22: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t23: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t24 = cat_w(t22, t23);
	let t25 = t21 + t24;
	let t26 = t25 + splat64(1u64.wrapping_mul(8u64));
	sta_u64(t26, live, x2);
	let t27 = x0 + splat64(64u64);
	let t28 = lda_u64(t27, live);
	let t29 = x2 * x2;
	let t30 = t28 + t29;
	sta_u64(t27, live, t30);
}

/// `clif_f16_number`.
pub(super) unsafe fn i7739fb52b77b7fc1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i113c7bc341762bfa(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = if72cbdec4342f6e2(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `text_byte`.
pub(super) unsafe fn i777b2e698969b3c0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(36u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = x0 + splat64_n(32u64);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = ceq_r(t2, t5);
	let t7 = live & t6;
	if any_n(&t7) {
		let t8 = x0 + splat64_n(24u64);
		let t9 = x0 + splat64_n(28u64);
		let t10 = i61d591f992e0593d(l, lid0, t7, x0, t8, t9);
		let t11 = x0 + splat64_n(32u64);
		sta_u32_n(t11, t7, t10);
		let t12 = x0 + splat64_n(36u64);
		let t13 = Z2;
		sta_u32_n(t12, t7, t13);
		let t14 = x0 + splat64_n(32u64);
		let t15 = addrs_w_n(t14, t7);
		let t16 = ldj_u32_n(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ceq_r(t16, t13);
		let t18 = t7 & t17;
		{
			let t19 = splat_n((-1i32) as u32);
			res = bsl_r(t18, t19, res);
			live = live & !t18;
		}
		let t20 = t7 & live;
		if any_n(&t20) {
			let t21 = x0 + splat64_n(32u64);
			let t22 = addrs_w_n(t21, t20);
			let t23 = ldj_u32_n(|j| (t22[j] as *const u8) as *const u8);
			let t24 = splat_n(4294967295u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t20 & t25;
			{
				let t27 = splat_n((-2i32) as u32);
				res = bsl_r(t26, t27, res);
				live = live & !t26;
			}
		}
	}
	if any_n(&live) {
		let t28 = x0 + splat64_n(28u64);
		let t29 = addrs_w_n(t28, live);
		let t30 = ldj_u32_n(|j| (t29[j] as *const u8) as *const u8);
		let t31 = x0 + splat64_n(36u64);
		let t32 = addrs_w_n(t31, live);
		let t33 = ldj_u32_n(|j| (t32[j] as *const u8) as *const u8);
		let t34 = t33;
		let t35 = splat_n(1u32);
		let t36 = t33 + t35;
		sta_u32_n(t31, live, t36);
		let t37 = splat_n(8u32);
		let t38 = t37 * t34;
		let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t30[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[r], vdupq_n_u32(31)))))));
		let t40 = splat_n(255u32);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `replaced_one`.
pub(super) unsafe fn i77df325e611dc04e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<4>, x3: R<2>, x4: u32, x5: u32, x6: R<4>, x7: R<2>) -> R<2> {
	let mut x8 = [[0u8; 112]; 8];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iaa1c51b1d8182353(l, lid0, live, x2, x3);
	let t1 = splat_n(0i32 as u32);
	let t2: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r]))));
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any_n(&live) {
		let t5 = Z2;
		let t6 = i64ca4bf1e36de82e(l, lid0, live, x2, x3, t5);
		let t7 = if12dd258eb9f1f5e(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words2(live);
		for j in 0..8 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota_n(0u32);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w_n(lo_n(t10), lo_n(t11));
		let t13 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t12;
		let t14 = cat_w_n(lo_n(t13), hi_n(t13));
		x9 = i79d6bd3ec0d1d6ef(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat_n(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = t15 & t17;
			if !any_n(&t15) { break; }
			let t18 = i286350d43f8adefe(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, t5, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
			let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
			let t23 = cat_w_n(lo_n(t21), lo_n(t22));
			let t24 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t23;
			let t25 = cat_w_n(lo_n(t24), hi_n(t24));
			x9 = i79d6bd3ec0d1d6ef(l, lid0, t20, t25);
			t15 = t15 & live;
		}
		if any_n(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i64ca4bf1e36de82e(l, lid0, live, x2, x3, t5);
				let t27 = if12dd258eb9f1f5e(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words2(live);
				for j in 0..8 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
				let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
				let t31 = cat_w_n(lo_n(t29), lo_n(t30));
				let t32 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t31;
				let t33 = cat_w_n(lo_n(t32), hi_n(t32));
				x11 = i79d6bd3ec0d1d6ef(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat_n(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = t34 & t36;
					if !any_n(&t34) { break; }
					let t37 = i286350d43f8adefe(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = t34 & t37;
					if any_n(&t38) {
						let t39 = ne64_n(x6, splat64_n(0u64));
						let t40 = t38 & t39;
						if any_n(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = x7 + x10;
								let t42 = splat64_n(arg0 as usize as u64);
								let t43 = splat_n(x1);
								let t44 = splat_n(x12);
								let t45 = ie6d83da4ca3fb487(l, lid0, t40, t42, t43, x11, t44);
								ib675ea44b080267e(l, lid0, t40, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = x7 + x10;
							let t48 = splat_n((-1i32) as u32);
							i5096e9f8c9a4892e(l, lid0, t40, x6, t47, t48);
						}
						let t49 = x10;
						x10 = x10 - t38;
					}
					let t50 = t34 & live;
					let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
					let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
					let t53 = cat_w_n(lo_n(t51), lo_n(t52));
					let t54 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t53;
					let t55 = cat_w_n(lo_n(t54), hi_n(t54));
					x11 = i79d6bd3ec0d1d6ef(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = i1608a8c6d9e8461e(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64_n(arg0 as usize as u64);
					let t57 = splat_n(x1);
					let t58 = splat_n(x13);
					let t59 = i6c1d30436609d99f(l, lid0, live, t56, t57, t58);
					let t60 = live & t59;
					if any_n(&t60) {
						let t61 = ne64_n(x6, splat64_n(0u64));
						let t62 = t60 & t61;
						if any_n(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = x7 + x10;
								let t64 = splat64_n(arg0 as usize as u64);
								let t65 = splat_n(x1);
								let t66 = splat_n(x13);
								let t67 = splat_n(x15);
								let t68 = ie6d83da4ca3fb487(l, lid0, t62, t64, t65, t66, t67);
								ib675ea44b080267e(l, lid0, t62, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = x7 + x10;
							let t71 = splat_n((-1i32) as u32);
							i5096e9f8c9a4892e(l, lid0, t62, x6, t70, t71);
						}
						let t72 = x10;
						x10 = x10 - t60;
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64_n(x6, splat64_n(0u64));
			let t75 = live & t74;
			{
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = x7 + x10;
					let t77 = splat_n(x16);
					let t78 = i64ca4bf1e36de82e(l, lid0, t75, x2, x3, t77);
					ib675ea44b080267e(l, lid0, t75, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = x7 + x10;
				let t81 = splat_n(1i32 as u32);
				i5096e9f8c9a4892e(l, lid0, t75, x6, t80, t81);
			}
			let t82 = splat_n(1u32);
			let t83 = x10 + t82;
			res = bsl_r(live, t83, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn i77fccbe397483885(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
	let mut x10 = Z2;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i7cfef3f5fa51ac99(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i7cfef3f5fa51ac99(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i7cfef3f5fa51ac99(l, lid0, live, x0b, x0i, 48u32);
	x6 = i8c46470551f491a2(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64_n(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat_n(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any_n(&t1) { break; }
		let t3 = iota_n(x0i);
		let t4 = ix_on_n(t1, t3);
		let t5 = ld_u64_n(x0b as *const u8, t4, 16);
		let t6 = splat64_n(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		let t9 = addrs_w_n(t8, t1);
		x9 = ldj_u64_n(|j| (t9[j] as *const u8) as *const u8);
		let t10 = eq64_n(x9, splat64_n(0u64));
		let t11 = t1 & t10;
		{
			let t12 = splat_n(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t1 & live;
		if any_n(&t13) {
			let t14: R<2> = lo_n(x9);
			let t15 = splat_n(1u32);
			x10 = t14 - t15;
			let t16 = x9 & splat64_n(18446744069414584320u64);
			let t17 = eq64_n(t16, x7);
			let t18: R<2> = lo_n(x10);
			let t19 = ge64_n(cat_w_n(t18, Z2), x3);
			let t20 = t17 & t19;
			let t21: R<2> = lo_n(x10);
			let t22 = lt64_n(cat_w_n(t21, Z2), x4);
			let t23 = t20 & t22;
			let t24 = t13 & t23;
			let mut t25: R<2> = t23;
			if any_n(&t24) {
				let t26: R<2> = lo_n(x10);
				let t27 = cat_w_n(t26, Z2) - x3;
				let t28 = ia6d8cc2a0b487e77(l, lid0, t24, x0b, x0i, t27, x1b, x1i);
				t25 = bsl_r(t24, t28, t25);
			}
			let t29 = t13 & t25;
			{
				res = bsl_r(t29, x10, res);
				live = live & !t29;
			}
		}
		let t30 = t1 & live;
		let t31 = x8 + splat64_n(1u64);
		x8 = t31 & x5;
		t1 = t1 & live;
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn i78532fe597dd0a72(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i210ee14c8ba62c80(l, lid0, live, t2, 1u32);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b as *const u8, t3, 64);
	res = ic3c3d5bf3f123ba8(l, lid0, live, t4, x1, x2);
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn i78af36a2b5e79b49(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, mut x1: R<8>, mut x2: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<8> = lo(t2);
		let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6: R<8> = lo(t5);
		let t7 = x0 + cat_w(t6, Z8);
		sta_u8(t7, t0, t4);
		let t8 = t0 & live;
		let t9 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t8, t9, x2);
	}
	let t10: R<8> = lo(x2);
	let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<8> = lo(t14);
	let t16 = x0 + cat_w(t15, Z8);
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i79d6bd3ec0d1d6ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat_n(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any_n(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = x0 + splat64_n(104u64);
			let t5 = addrs_w_n(t4, t3);
			let t6 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
			let t7 = x0 + splat64_n(108u64);
			let t8 = addrs_w_n(t7, t3);
			let t9 = ldj_u32_n(|j| (t8[j] as *const u8) as *const u8);
			let t10 = clt_r(t6, t9);
			t3 = t3 & t10;
			if !any_n(&t3) { break; }
			let mut t11 = Z2;
			let t12 = x0 + splat64_n(96u64);
			let t13 = addrs_w_n(t12, t3);
			let t14 = ldj_u32_n(|j| (t13[j] as *const u8) as *const u8);
			let t15 = splat_n(1u32);
			let t16 = ceq_r(t14, t15);
			let mut t17 = Z2;
			let t18 = t3 & t16;
			let t19 = t3 & !t16;
			if any_n(&t18) {
				let t20 = x0 + splat64_n(8u64);
				let t21 = addrs_w_n(t20, t18);
				let t22 = ldj_u64_n(|j| (t21[j] as *const u8) as *const u8);
				let t23 = x0 + splat64_n(100u64);
				let t24 = addrs_w_n(t23, t18);
				let t25 = ldj_u32_n(|j| (t24[j] as *const u8) as *const u8);
				let t26 = x0 + splat64_n(104u64);
				let t27 = addrs_w_n(t26, t18);
				let t28 = ldj_u32_n(|j| (t27[j] as *const u8) as *const u8);
				let t29: R<2>;
				let t30 = bits_n(&t18);
				if t30.count_ones() <= 2 {
					let t31 = words4(t22);
					let t32 = words2(t25);
					let t33 = words2(t28);
					let mut t34 = [0u32; 8];
					let mut t35 = t30;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = splat64_n((((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8) as usize as u64);
						let t37 = splat_n(t32[j]);
						let t38 = splat_n(t33[j]);
						let t39 = i90ef5dd32c47773f(l, lid0, splat_n(u32::MAX), t36, 0u64, t37, t38);
						t34[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t29 = regs2(t34);
				} else {
					t29 = i90ef5dd32c47773f(l, lid0, t18, t22, 0u64, t25, t28);
				}
				t17 = bsl_r(t18, t29, t17);
			}
			{
				let t40 = x0 + splat64_n(104u64);
				let t41 = addrs_w_n(t40, t19);
				let t42 = ldj_u32_n(|j| (t41[j] as *const u8) as *const u8);
				t17 = bsl_r(t19, t42, t17);
			}
			x1 = t17;
			let t43 = x0 + splat64_n(104u64);
			let t44 = addrs_w_n(t43, t3);
			let t45 = ldj_u32_n(|j| (t44[j] as *const u8) as *const u8);
			let t46 = t45;
			let t47 = t45 + t15;
			sta_u32_n(t43, t3, t47);
			let t48 = x0 + splat64_n(8u64);
			let t49 = t48 + splat64_n(32u64);
			let t50 = addrs_w_n(t49, t3);
			let t51 = ldj_u32_n(|j| (t50[j] as *const u8) as *const u8);
			let t52 = clt_r(x1, t51);
			let t53 = x0 + splat64_n(8u64);
			let t54 = t53 + splat64_n(36u64);
			let t55 = addrs_w_n(t54, t3);
			let t56 = ldj_u32_n(|j| (t55[j] as *const u8) as *const u8);
			let t57 = cge_r(x1, t56);
			let t58 = t52 | t57;
			let t59 = t3 & t58;
			if any_n(&t59) {
				t11 = t11 | t59;
			}
			let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t11[r])));
			if any_n(&t60) {
				let t61 = x0 + splat64_n(8u64);
				let t62 = x0 + splat64_n(92u64);
				let t63 = addrs_w_n(t62, t60);
				let t64 = ldj_u32_n(|j| (t63[j] as *const u8) as *const u8);
				let t65 = i89ef443c9b4d8e6a(l, lid0, t60, t61, x1, t64);
				let t66 = x0 + splat64_n(72u64);
				let t67 = addrs_w_n(t66, t60);
				let t68 = ldj_u64_n(|j| (t67[j] as *const u8) as *const u8);
				let t69 = ne64_n(t65, t68);
				let t70 = t60 & t69;
				if any_n(&t70) {
					let t71 = x0 + splat64_n(96u64);
					let t72 = addrs_w_n(t71, t70);
					let t73 = ldj_u32_n(|j| (t72[j] as *const u8) as *const u8);
					let t74 = Z2;
					let t75 = ceq_r(t73, t74);
					let t76 = t70 & t75;
					{
						let t77 = x0 + splat64_n(108u64);
						let t78 = addrs_w_n(t77, t76);
						let t79 = ldj_u32_n(|j| (t78[j] as *const u8) as *const u8);
						let t80 = x0 + splat64_n(104u64);
						sta_u32_n(t80, t76, t79);
					}
					t11 = t11 | t70;
				}
				let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t60[r], live[r]), t11[r])));
				if any_n(&t81) {
					let t82 = addrs_w_n(x0, t81);
					let t83 = ldj_u64_n(|j| (t82[j] as *const u8) as *const u8);
					let t84 = x0 + splat64_n(80u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t82[j].wrapping_add(80u64 as u64 as usize));
					let t86 = ldj_u32_n(|j| (t85[j] as *const u8) as *const u8);
					let t87 = x0 + splat64_n(84u64);
					let t88: [usize; 8] = core::array::from_fn(|j| t82[j].wrapping_add(84u64 as u64 as usize));
					let t89 = ldj_u32_n(|j| (t88[j] as *const u8) as *const u8);
					let t90 = x0 + splat64_n(8u64);
					let t91: [usize; 8] = core::array::from_fn(|j| t82[j].wrapping_add(8u64 as u64 as usize));
					let t92 = i1a6fa2efc1429daf(l, lid0, t81, t83, t86, t89, t90, x1);
					let t93 = t81 & t92;
					{
						res = bsl_r(t93, x1, res);
						live = live & !t93;
					}
				}
			}
			t3 = t3 & live;
		}
		let t94: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any_n(&t94) {
			let t95 = x0 + splat64_n(88u64);
			let t96 = addrs_w_n(t95, t94);
			let t97 = ldj_u32_n(|j| (t96[j] as *const u8) as *const u8);
			let t98 = splat_n(4294967295u32);
			let t99 = ceq_r(t97, t98);
			let t100 = t94 & t99;
			{
				res = bsl_r(t100, t98, res);
				live = live & !t100;
			}
			let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t2[r])));
			if any_n(&t101) {
				let t102 = x0 + splat64_n(88u64);
				let t103 = addrs_w_n(t102, t101);
				let t104 = ldj_u32_n(|j| (t103[j] as *const u8) as *const u8);
				ideb975a34b19659d(l, lid0, t101, x0, t104);
			}
		}
		let t105 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `delta_group_scan`.
pub(super) unsafe fn i79fa667414701705(l: &Launch, lid0: u32, x0: R<16>, x1: R<8>, x2: R<8>, x3: u32, x4: u32, arg8: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z8; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = Z8;
	x6 = t0;
	x7 = 0u32;
	loop {
		let t1 = splat(x7);
		let t2 = clt_r(t1, x2);
		if !any(&t2) { break; }
		x8 = x3.wrapping_add(x7);
		let t3 = iota(x8);
		let t4 = clt_r(t3, x2);
		let mut t5 = Z8;
		let t6 = !t4;
		{
			let t7: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t8 = x1 + t7;
			let t9: R<8> = lo(t8);
			let t10 = x0 + cat_w(t9, Z8);
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x9 = t5;
		let t12 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t13 = iota(0u32);
		x10_0 = ld_u32((t12.as_ptr() as *const u8) as *const u8, t13, 8);
		x10_4 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 8);
		let t14 = clt_r(t3, x2);
		{
			let t15 = x6 + x10_0;
			let t16: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t17 = x1 + t16;
			let t18: R<8> = lo(t17);
			let t19 = x0 + cat_w(t18, Z8);
			sta_u32(t19, t14, t15);
		}
		x6 = x6 + x10_4;
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i7a3a4b67293210a7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i18264efa02b95c6b(l, lid0, live, x0, t2);
	}
}

/// `cache_slots_at`.
pub(super) unsafe fn i7b205f68b77f993c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(360u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3: R<2> = lo_n(t2);
	let t4 = splat_n(32u32);
	res = t3 + t4;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn i7b5b833e1fc5e787(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i4d934c5f2fed3dbd(l, lid0, live, x0, x1, x2);
	let t1 = splat_n(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat_n(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `src_get`.
pub(super) unsafe fn i7bc93112cbea6d76(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64_n(t2, splat64_n(0u64));
	let t4 = live & t3;
	if any_n(&t4) {
		let t5 = ix_on_n(t4, t0);
		let t6 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i64ca4bf1e36de82e(l, lid0, t4, t6, x1, x2);
		res = bsl_w_n(t4, t7, res);
		live = live & !t4;
	}
	if any_n(&live) {
		let t8 = ib9ca377d109d2ecc(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = Z4;
		let t10 = live & x4;
		let t11 = live & !x4;
		if any_n(&t10) {
			let t12 = ix_on_n(t10, t0);
			let t13 = ld_u64_n(x0b as *const u8, t12, 40);
			let t14 = ix_on_n(t10, t0);
			let t15 = ld_u32_n(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 40);
			let t16 = idfcb48ff7d8e4552(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w_n(t10, t16, t9);
		}
		if any_n(&t11) {
			let t17 = i78532fe597dd0a72(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w_n(t11, t17, t9);
		}
		res = bsl_w_n(live, t9, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn i7bed50cfe53c3a5b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x1 + splat64_n((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = addrs_w_n(t0, live);
	res = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	return res;
}

/// `atoms_word`.
pub(super) unsafe fn i7cfef3f5fa51ac99(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 16);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = t4 + splat64_n(x1 as u64);
	let t6 = t2 + t5;
	let t7 = addrs_w_n(t6, live);
	res = ldj_u64_n(|j| (t7[j] as *const u8) as *const u8);
	return res;
}

/// `state_live`.
pub(super) unsafe fn i7d9b564922eb8dc4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i91dea9df39a89793(l, lid0, live, x0, x1, x2);
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = iaf29fa530fc3ee75(l, lid0, live, x0, x3);
		x4 = ib81baa8222201241(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any_n(&t5) { break; }
			let t7 = iaf29fa530fc3ee75(l, lid0, t5, x0, x5);
			let t8 = i1c37f4e3faea9d89(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any_n(&t11) {
				let t12 = iota_n(0u32);
				let t13 = ix_on_n(t11, t12);
				x5 = ld_u32_n((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any_n(&live) {
			let t15 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rows_col`.
pub(super) unsafe fn i7dcf4d531fbced04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z4; 9];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x3 = splat64_n(0u64);
	x4 = Z2;
	x3 = x1;
	x4 = x2;
	let t0 = x3 + splat64_n(24u64);
	let t1 = x0 + t0;
	let t2 = addrs_w_n(t1, live);
	x5 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	x6 = sx64_n(x5);
	x7 = x3 + splat64_n(24u64);
	x8 = x7 & splat64_n(18446744073709551608u64);
	x9 = x6 * splat64_n(8u64);
	x10 = x8 + x9;
	x11 = cat_w_n(lo_n(x4), Z2);
	x12 = x11 * splat64_n(776u64);
	x13 = x10 + x12;
	res = x13;
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i7ddc2bb75016c3ba(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7e29aaddca780ef1(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any_n(&t2) {
		let t4 = ib16d8e7ba418c146(l, lid0, t2, x0, x1);
		let t5 = splat_n(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `order_fences_inner`.
pub(super) unsafe fn i7deb073d44333215(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = ic4934a6e03851c49(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t13 = addrs_w_n(x11, live);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t15, 128);
		let t17 = splat_n(4u32);
		let t18 = t17 * x9;
		let t19 = splat_n(64u32);
		let t20 = t18 * t19;
		let t21 = t16 + t20;
		let t22: R<2> = lo_n(t21);
		let t23 = x11 + cat_w_n(t22, Z2);
		let t24 = addrs_w_n(t23, live);
		let t25 = ldj_u32_n(|j| (t24[j] as *const u8) as *const u8);
		let t26 = ix_on_n(live, t14);
		let t27 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t26, 128);
		let t28 = ia8f1d18899634944(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t25, t27);
		let t29 = ix_on_n(live, t14);
		let t30 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t29, 128);
		let t31 = splat_n(8u32);
		let t32 = t31 * x9;
		let t33 = t30 + t32;
		let t34: R<2> = lo_n(t33);
		let t35 = x11 + cat_w_n(t34, Z2);
		sta_u64_n(t35, live, t28);
	}
}

/// `cache_open_open_inner`.
pub(super) unsafe fn i7dfb6dc417034a1b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let [mut x7, mut x9, mut x12] = [Z2; 3];
	let mut x10 = Z4;
	let mut live = splat_n(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat_n(32u32);
	let t3 = x7 * t2;
	let t4 = iota_n(gid0);
	x9 = t4 - t3;
	let t5 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any_n(&t7) {
		let t9 = i5fa2641f06b4ba65(l, lid0, t7, arg5);
		let t10 = splat_n(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any_n(&live) {
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t13 = addrs_w_n(x10, live);
		x11 = (arg2 as *const u64).read_unaligned();
		let t14 = x10 + splat64_n(336u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t16 = ldj_u64_n(|j| (t15[j] as *const u8) as *const u8);
		let t17 = eq64_n(t16, splat64_n(0u64));
		let t18 = x10 + splat64_n(328u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
		let t20 = ldj_u64_n(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64_n(t20, splat64_n(x11));
		x12 = t17 & t21;
		let t22 = x10 + splat64_n(320u64);
		let t23: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t24 = splat64_n(64u64);
		sta_u64_n(t22, live, t24);
		let mut t25 = Z2;
		let t26 = live & x12;
		let t27 = live & !x12;
		{
			let t28 = splat_n(1u32);
			t25 = bsl_r(t26, t28, t25);
		}
		{
			t25 = bsl_r(t27, t0, t25);
		}
		let t29 = x10 + splat64_n(344u64);
		let t30: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(344u64 as u64 as usize));
		let t31 = cat_w_n(lo_n(t25), Z2);
		sta_u64_n(t29, live, t31);
		let t32 = !x12;
		let t33 = live & t32;
		{
			let t34 = x10 + splat64_n(352u64);
			let t35: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(352u64 as u64 as usize));
			let t36 = splat64_n(0u64);
			sta_u64_n(t34, t33, t36);
			let t37 = x10 + splat64_n(360u64);
			let t38: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(360u64 as u64 as usize));
			sta_u64_n(t37, t33, t36);
			let t39 = x10 + splat64_n(368u64);
			let t40: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(368u64 as u64 as usize));
			sta_u64_n(t39, t33, t36);
			let t41 = x10 + splat64_n(376u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(376u64 as u64 as usize));
			sta_u64_n(t41, t33, t36);
			let t43 = x10 + splat64_n(328u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
			sta_u64_n(t43, t33, t36);
		}
		let t45 = x10 + splat64_n(336u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t47 = splat64_n(1u64);
		sta_u64_n(t45, live, t47);
	}
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i7e29aaddca780ef1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iccb433f8e3c5766b(l, lid0, live, x0, x1);
	let t1 = splat_n(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `merge_place_items_inner`.
pub(super) unsafe fn i7e8984947bfb14b1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ic206532513ab0535(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `docs_module`.
pub(super) unsafe fn i7ef0feefc5d3b337(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z8;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<8> = lo(t6);
	let t8 = x0 + cat_w(t7, Z8);
	res = lda_u64(t8, live);
	return res;
}

/// `consolidate_count_items_n`.
pub(super) unsafe fn i7ef2ea5f7dabab54(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x7_12, mut x6_36] = [Z8; 2];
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
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i7f36748dfdf393d9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i736cf565ddd64d34(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat_n(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `k0_term`.
pub(super) unsafe fn i7f5aa8269f3273ed(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x6 = [[0u8; 24]; 8];
	let mut x7 = [[0u8; 24]; 8];
	let mut x8 = [[0u8; 24]; 8];
	let mut x9 = [[0u8; 16]; 8];
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w_n(lo_n(t1), lo_n(t2));
	let t4 = splat64_n(x0b as usize as u64) + t3;
	let t5 = cat_w_n(lo_n(t4), hi_n(t4));
	x4 = ib16d8e7ba418c146(l, lid0, live, t5, x2);
	let t6 = splat_n(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any_n(&t8) {
		loop {
			let t9 = words2(t8);
			for j in 0..8 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on_n(t8, t0);
			let t11 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t10, 200);
			let t12 = iota_n(0u32);
			let t13 = words2(t12);
			stj_u64_n(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w_n(lo_n(x2), Z2);
			let t15 = words2(t12);
			stj_u64_n(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16 = idcdfaae6f122a1f2(l, lid0, t8, x0b, x0i, x2);
			let t17 = words2(t12);
			stj_u64_n(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 24));
			let t18: R<2> = R(core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24))));
			let t19: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24))));
			let t20 = cat_w_n(lo_n(t18), lo_n(t19));
			let t21 = splat64_n((x6.as_mut_ptr() as *const u8) as usize as u64) + t20;
			let t22 = cat_w_n(lo_n(t21), hi_n(t21));
			iddf877c58dfc0a21(l, lid0, t8, x1b, x1i, 3u32, t22);
			if !(0i32 != 0) { break; }
		}
	}
	let t23 = live & !t7;
	if any_n(&t23) {
		let t24 = splat_n(46u32);
		let t25 = ceq_r(x4, t24);
		let t26 = t23 & t25;
		if any_n(&t26) {
			let t27 = i19b4597adb756812(l, lid0, t26, x0b, x0i, x2);
			let t28 = Z2;
			let t29 = ceq_r(t27, t28);
			let t30 = t26 & t29;
			if any_n(&t30) {
				let mut t31 = t30;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t31, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t31, t28, res);
					live = live & !t31;
					t31 = t31 & live;
					if any_n(&t31) {
						let t32 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
						t31 = t31 & t32;
					}
					if !any_n(&t31) { break; }
				}
			}
			let t33 = t26 & live;
			if any_n(&t33) {
				loop {
					let t34 = words2(t33);
					for j in 0..8 { if t34[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t35 = ix_on_n(t33, t0);
					let t36 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t35, 200);
					let t37 = iota_n(0u32);
					let t38 = words2(t37);
					stj_u64_n(t33, t36, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 24));
					let t39 = cat_w_n(lo_n(x2), Z2);
					let t40 = words2(t37);
					stj_u64_n(t33, t39, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t40[j] as usize * 24));
					let t41 = i19b4597adb756812(l, lid0, t33, x0b, x0i, x2);
					let t42 = cat_w_n(lo_n(t41), Z2);
					let t43 = words2(t37);
					stj_u64_n(t33, t42, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t43[j] as usize * 24));
					let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(24))));
					let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(24))));
					let t46 = cat_w_n(lo_n(t44), lo_n(t45));
					let t47 = splat64_n((x7.as_mut_ptr() as *const u8) as usize as u64) + t46;
					let t48 = cat_w_n(lo_n(t47), hi_n(t47));
					iddf877c58dfc0a21(l, lid0, t33, x1b, x1i, 4u32, t48);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t49 = t23 & !t25;
		if any_n(&t49) {
			let t50 = splat_n(44u32);
			let t51 = ceq_r(x4, t50);
			let t52 = t49 & t51;
			if any_n(&t52) {
				let t53 = iaab20dddd3a0dce5(l, lid0, t52, x0b, x0i, x2, &mut x5);
				let t54 = !t53;
				let t55 = t52 & t54;
				if any_n(&t55) {
					let mut t56 = t55;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t56, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t57 = splat_n(1u32);
						res = bsl_r(t56, t57, res);
						live = live & !t56;
						t56 = t56 & live;
						if any_n(&t56) {
							let t58 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
							t56 = t56 & t58;
						}
						if !any_n(&t56) { break; }
					}
				}
				let t59 = t52 & live;
				if any_n(&t59) {
					loop {
						let t60 = words2(t59);
						for j in 0..8 { if t60[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t61 = ix_on_n(t59, t0);
						let t62 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t61, 200);
						let t63 = iota_n(0u32);
						let t64 = words2(t63);
						stj_u64_n(t59, t62, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t64[j] as usize * 24));
						let t65 = cat_w_n(lo_n(x2), Z2);
						let t66 = words2(t63);
						stj_u64_n(t59, t65, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t66[j] as usize * 24));
						let t67 = words2(t63);
						stj_u64_n(t59, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t67[j] as usize * 24));
						let t68: R<2> = R(core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(24))));
						let t69: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(24))));
						let t70 = cat_w_n(lo_n(t68), lo_n(t69));
						let t71 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t70;
						let t72 = cat_w_n(lo_n(t71), hi_n(t71));
						iddf877c58dfc0a21(l, lid0, t59, x1b, x1i, 5u32, t72);
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t73 = t49 & !t51;
			if any_n(&t73) {
				let t74 = splat_n(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = t73 & t75;
				if any_n(&t76) {
					loop {
						let t77 = words2(t76);
						for j in 0..8 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = ix_on_n(t76, t0);
						let t79 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t78, 200);
						let t80 = iota_n(0u32);
						let t81 = words2(t80);
						stj_u64_n(t76, t79, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 16));
						let t82 = cat_w_n(lo_n(x2), Z2);
						let t83 = words2(t80);
						stj_u64_n(t76, t82, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t83[j] as usize * 16));
						let t84: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t80[r])));
						let t85: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t80[r])));
						let t86 = cat_w_n(t84, t85);
						let t87 = splat64_n((x9.as_mut_ptr() as *const u8) as usize as u64) + t86;
						let t88 = cat_w_n(lo_n(t87), hi_n(t87));
						iddf877c58dfc0a21(l, lid0, t76, x1b, x1i, 6u32, t88);
						if !(0i32 != 0) { break; }
					}
				}
				let t89 = t73 & !t75;
				if any_n(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t91 = splat_n(2u32);
						res = bsl_r(t90, t91, res);
						live = live & !t90;
						t90 = t90 & live;
						if any_n(&t90) {
							let t92 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
							t90 = t90 & t92;
						}
						if !any_n(&t90) { break; }
					}
				}
			}
		}
	}
	if any_n(&live) {
		let t93 = splat_n(4294967295u32);
		res = bsl_r(live, t93, res);
		live = live & !live;
	}
	res
}

