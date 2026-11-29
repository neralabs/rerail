//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i13b4b0d4a16ee8e3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z8; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z16; 54];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = Z8;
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
	x21 = cat_w(lo(x5), Z8);
	x22 = cat_w(lo(x6), Z8);
	let t2: R<8> = lo(x21);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<8> = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = x23 + splat64(1u64);
	let t6 = ia50f8f01f1558ab1(l, lid0, live, x24);
	x25 = cat_w(lo(t6), Z8);
	x26 = splat64(63u64) - x25;
	x27 = 1u64;
	let t7: R<8> = lo(x26);
	let t8 = t7 & t3;
	let t9: R<8> = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = x28 + splat64(18446744073709551615u64);
	let t10: R<8> = lo(x21);
	let t11 = t10 & t3;
	let t12: R<8> = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = x22 - x30;
	x32 = x21 + x26;
	x33 = x32 + splat64(18446744073709551614u64);
	let t13: R<8> = lo(x33);
	let t14 = t13 & t3;
	let t15: R<8> = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t16: R<8> = lo(x33);
	let t17 = t16 & t3;
	let t18: R<8> = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = x37 + splat64(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64(x36, 3u64 as u32);
	x40 = x4 + x39;
	let t19 = x40 + splat64(8u64);
	let t20 = x0 + t19;
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = lo(x8) & t21;
	x41 = cat_w(lo(t22), Z8);
	let t23 = ne64(x41, splat64(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r])));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = t25 & live;
	if any(&t26) {
		x43 = x8 & splat64(18446744073709551614u64);
		x44 = x4 + x43;
		x45 = lo(x7);
		x46 = ie6286eaa0235c1af(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = x0 + x4;
		x48 = lda_u32(t27, live);
		x10 = i4c99a37042755def(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r])));
		let t30 = cne_r(x49, t24);
		let t31 = t30 & live;
		if any(&t31) {
			let t32 = x0 + x10;
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), Z8);
			let t33 = x4 + splat64(4u64);
			let t34 = x0 + t33;
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
			let t36 = cne_r(x50, t24);
			let t37 = t36 & live;
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(18446744071562067968u64 as u32);
				let t39 = ceq_r(x14, t38);
				x52 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r])));
				let t40 = cne_r(x52, t24);
				let t41 = t40 & live;
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = x4 + x56;
					let t42 = x0 + x17;
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					't43: loop {
						if !(1i32 != 0) { break; }
						't44: {
							let t45 = clt_r(x18, x19);
							x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r])));
							let t46 = cne_r(x61, t24);
							let t47 = t46 & live;
							if any(&t47) {
								x62 = x19 - x18;
								x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
								x64 = x18 + x63;
								x65 = cat_w(lo(x64), Z8);
								x66 = shl64(x65, 3u64 as u32);
								x67 = x17 + x66;
								let t48 = x67 + splat64(8u64);
								let t49 = x0 + t48;
								x68 = lda_u32(t49, live);
								let t50 = cle_r(x68, x6);
								x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r])));
								x70 = x64 + t21;
								let t51 = cne_r(x69, t24);
								let mut t52 = Z8;
								let t53 = live & t51;
								let t54 = live & !t51;
								{
									t52 = bsl_r(t53, x70, t52);
								}
								{
									t52 = bsl_r(t54, x18, t52);
								}
								x71 = t52;
								let t55 = cne_r(x69, t24);
								let mut t56 = Z8;
								let t57 = live & t55;
								let t58 = live & !t55;
								{
									t56 = bsl_r(t57, x19, t56);
								}
								{
									t56 = bsl_r(t58, x64, t56);
								}
								x72 = t56;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't44;
							} else {
								x75 = x18;
								x20 = x75;
								break 't43;
							}
						}
					}
					x76 = cat_w(lo(x20), Z8);
					x77 = shl64(x76, 3u64 as u32);
					x78 = x17 + x77;
					let t59 = x78 + splat64(4u64);
					let t60 = x0 + t59;
					x79 = lda_u32(t60, live);
					x80 = cat_w(lo(x79), Z8);
					x81 = shl64(x80, 32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t61 = x0 + x10;
			x86 = lda_u64(t61, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `by_pos`.
pub(super) unsafe fn i13bd833139b837c7(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 128);
	let t3 = t2 + x1;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
	let t6 = t5 + x2;
	res = i8971834d03ebc437(l, lid0, live, x0b, x0i, t3, t6);
	return res;
}

/// `merge_count_inner`.
pub(super) unsafe fn i14840f851656140b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [Z8; 8];
	let [mut x17, mut x16_0] = [Z16; 2];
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
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t26 = splat(64u32);
		let t27 = x13 * t26;
		let t28 = splat(x20);
		let t29 = t27 + t28;
		let t30 = iota(x9);
		x21 = t29 + t30;
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = t33 & t31;
		let mut t35 = Z8;
		let t36 = !t34;
		{
			let t37 = splat(4u32);
			let t38 = t37 * x21;
			let t39 = x16_24 + t38;
			let t40: R<8> = lo(t39);
			let t41 = x16_0 + cat_w(t40, Z8);
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(0i32 as u32);
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(0i32 as u32);
		let t45 = cne_r(x22, t44);
		let mut t46 = Z8;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i72356638ef934b81(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = x18.wrapping_add(t49);
		let t50: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r]))));
		let mut t51 = Z8;
		let t52 = !t50;
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i72356638ef934b81(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = x19.wrapping_add(t54);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = live & t56;
		{
			let t58 = splat(4u32);
			let t59 = t58 * x13;
			let t60 = x16_28 + t59;
			let t61: R<8> = lo(t60);
			let t62 = x16_0 + cat_w(t61, Z8);
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = t58 * x13;
			let t65 = x16_32 + t64;
			let t66: R<8> = lo(t65);
			let t67 = x16_0 + cat_w(t66, Z8);
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `blk`.
#[inline]
pub(super) unsafe fn i14dcb7a8e787edf1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = i30393d867bff4f74(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i15206524237ec63b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4)), vld1q_u32(t2.as_ptr().add(8)), vld1q_u32(t2.as_ptr().add(12)), vld1q_u32(t2.as_ptr().add(16)), vld1q_u32(t2.as_ptr().add(20)), vld1q_u32(t2.as_ptr().add(24)), vld1q_u32(t2.as_ptr().add(28))]);
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i159e372223df2191(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>, x3: R<8>, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z8; 12];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32);
	let t4 = t3 * x3;
	let t5 = t2 + t4;
	let t6: R<8> = lo(t5);
	let t7 = t1 + cat_w(t6, Z8);
	x7 = lda_u32(t7, splat(u32::MAX));
	let t8 = ld_u64(x1b as *const u8, t0, 64);
	let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t10 = t3 * x3;
	let t11 = t9 + t10;
	let t12: R<8> = lo(t11);
	let t13 = t8 + cat_w(t12, Z8);
	x8 = lda_u32(t13, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t14 = splat(64u32);
		let t15 = x3 * t14;
		let t16 = splat(x9);
		let t17 = t15 + t16;
		let t18 = iota(x4);
		x10 = t17 + t18;
		let t19 = iota(x0i);
		let t20 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = clt_r(x10, t20);
		let t22 = iota(x4.wrapping_add(x9));
		let t23 = clt_r(t22, t14);
		let t24 = t23 & t21;
		let mut t25 = Z8;
		let t26 = !t24;
		if any(&t24) {
			let t27 = ix_on(t24, t0);
			let t28 = ld_u64(x1b as *const u8, t27, 64);
			let t29 = ix_on(t24, t0);
			let t30 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
			let t31 = t3 * x10;
			let t32 = t30 + t31;
			let t33: R<8> = lo(t32);
			let t34 = t28 + cat_w(t33, Z8);
			let t35 = lda_u32(t34, t24);
			t25 = bsl_r(t24, t35, t25);
		}
		{
			let t36 = splat(0i32 as u32);
			t25 = bsl_r(t26, t36, t25);
		}
		x11 = t25;
		let t37 = splat(0i32 as u32);
		let t38 = cne_r(x11, t37);
		let mut t39 = Z8;
		let t40 = !t38;
		{
			let t41 = splat(1u32);
			t39 = bsl_r(t38, t41, t39);
		}
		{
			let t42 = Z8;
			t39 = bsl_r(t40, t42, t39);
		}
		let t43 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t39, x4, x5, arg8);
		let t44 = iota(0u32);
		x12_0 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t44, 8);
		x12_4 = ld_u32((t43.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t45: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
		let mut t46 = Z8;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			let t49 = Z8;
			t46 = bsl_r(t47, t49, t46);
		}
		let t50 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t46, x4, x5, arg8);
		x13_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t44, 8);
		x13_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t51 = cne_r(x11, t37);
		if any(&t51) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t52 = ix_on(t51, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 64);
			let t54 = ix_on(t51, t0);
			let t55 = ld_u64(x1b as *const u8, t54, 64);
			let t56 = ix_on(t51, t0);
			let t57 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t56, 64);
			let t58 = ix_on(t51, t0);
			let t59 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t58, 64);
			let t60 = splat(12u32);
			let t61 = ifcdb611415f47ad9(l, lid0, t51, t55, t60, t57, t59);
			let t62 = t3 * x10;
			let t63 = t61 + t62;
			let t64: R<8> = lo(t63);
			let t65 = t53 + cat_w(t64, Z8);
			x16 = lda_u32(t65, t51);
			let t66 = ix_on(t51, t0);
			let t67 = ld_u64(x1b as *const u8, t66, 64);
			let t68 = ix_on(t51, t0);
			let t69 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t68, 64);
			let t70 = t3 * x14;
			let t71 = t69 + t70;
			let t72: R<8> = lo(t71);
			let t73 = t67 + cat_w(t72, Z8);
			sta_u32(t73, t51, x16);
			let t74: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
			let mut t75 = Z8;
			let t76 = t51 & t74;
			let t77 = t51 & !t74;
			{
				let t78 = splat(1u32);
				t75 = bsl_r(t76, t78, t75);
			}
			{
				let t79 = splat(4294967295u32);
				t75 = bsl_r(t77, t79, t75);
			}
			let t80 = ix_on(t51, t0);
			let t81 = ld_u64(x1b as *const u8, t80, 64);
			let t82 = ix_on(t51, t0);
			let t83 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t82, 64);
			let t84 = t3 * x14;
			let t85 = t83 + t84;
			let t86: R<8> = lo(t85);
			let t87 = t81 + cat_w(t86, Z8);
			sta_u32(t87, t51, t75);
			let t88 = ix_on(t51, t0);
			let t89 = ld_u64(x1b as *const u8, t88, 64);
			let t90 = ix_on(t51, t0);
			let t91 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t90, 64);
			let t92 = t3 * x14;
			let t93 = t91 + t92;
			let t94: R<8> = lo(t93);
			let t95 = t89 + cat_w(t94, Z8);
			sta_u32(t95, t51, x15);
			let t96: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r]))));
			let t97 = t51 & t96;
			if any(&t97) {
				x17 = 0u32;
				x18 = id3e580d9edf3d164(l, lid0, t97, x0b, x0i);
				let mut t98 = t97;
				loop {
					let t99 = splat(x17);
					let t100 = clt_r(t99, x18);
					t98 = t98 & t100;
					if !any(&t98) { break; }
					let t101 = i634b67ef59769b9f(l, lid0, t98, x2);
					let t102 = splat(x17);
					let t103 = i1354f93001c4d358(l, lid0, t98, x0b, x0i, x16, t102);
					i801573016e8a5ee4(l, lid0, t98, x2, t101, x15, x17, t103);
					let t104 = t98 & live;
					let t105 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `merge_segments_items_n`.
pub(super) unsafe fn i16103b4daae2b3ff(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
	res = x6_36;
	return res;
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i1625fbe83b9632ca(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ibd318c5885695941(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i165b518729c8f046(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t18 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = ia844d1631f17b13c(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = t25 * t26;
		let t28 = splat(32u32);
		let t29 = ia844d1631f17b13c(l, lid0, t14, t22, t28, t27);
		let t30 = t20 + t29;
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `consolidate_open_items_inner`.
pub(super) unsafe fn i16e426f15a548cce(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i73a590c1bd055c9b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i17f6d0e8ae24033d(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>, x2: &mut R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i8e3e002bb8e55d99(l, lid0, live, x0, x1);
	let t0 = splat(31u32);
	let t1 = i8576257fb07856a1(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
	res = x3;
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn i180de119cff8ff18(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>, x3: &mut R<8>) -> R<8> {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z8; 15];
	let [mut x4, mut x8, mut x14] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = ia06d7e7037d79df0(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
			t10 = t10 & live;
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = t10 & t12;
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z8;
		x6 = t14;
		x7 = i51ed1dabe5a19435(l, lid0, live, x4, x2);
		let mut t15 = live;
		loop {
			let t16 = cne_r(x7, t13);
			t15 = t15 & t16;
			if !any(&t15) { break; }
			let t17 = iaeb29051183d50ed(l, lid0, t15, x4, x7);
			let t18 = splat(26u32);
			let t19 = ceq_r(t17, t18);
			let t20 = t15 & t19;
			{
				let t21 = ceq_r(x6, t14);
				let mut t22 = Z8;
				let t23 = t20 & t21;
				let t24 = t20 & !t21;
				{
					t22 = bsl_r(t23, x7, t22);
				}
				{
					t22 = bsl_r(t24, x5, t22);
				}
				x5 = bsl_r(t20, t22, x5);
				let t25 = x6;
				x6 = x6 - t20;
			}
			let t26 = t15 & live;
			x7 = id33a55ee11405020(l, lid0, t26, x4, x2, x7);
		}
		let t27 = splat(1u32);
		let t28 = cne_r(x6, t27);
		let t29 = live & t28;
		if any(&t29) {
			let mut t30 = t29;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t30, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
				let t31 = splat(5u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
				t30 = t30 & live;
				if any(&t30) {
					let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t30 = t30 & t32;
				}
				if !any(&t30) { break; }
			}
		}
		if any(&live) {
			let t33 = i9f2ea8f352e68f8d(l, lid0, live, x4, x5, 29u32);
			let t34 = cne_r(t33, t13);
			let t35 = live & t34;
			if any(&t35) {
				let mut t36 = t35;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t36, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
					let t37 = splat(6u32);
					res = bsl_r(t36, t37, res);
					live = live & !t36;
					t36 = t36 & live;
					if any(&t36) {
						let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t36 = t36 & t38;
					}
					if !any(&t36) { break; }
				}
			}
			if any(&live) {
				let t39 = i9f2ea8f352e68f8d(l, lid0, live, x4, x2, 28u32);
				let t40 = cne_r(t39, t13);
				let t41 = live & t40;
				if any(&t41) {
					let mut t42 = t41;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t42, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t43 = splat(7u32);
						res = bsl_r(t42, t43, res);
						live = live & !t42;
						t42 = t42 & live;
						if any(&t42) {
							let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t42 = t42 & t44;
						}
						if !any(&t42) { break; }
					}
				}
				if any(&live) {
					let mut t45 = live;
					loop {
						x9 = i25b6e433711e782c(l, lid0, t45, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t46 = cne_r(x9, t13);
						let t47 = t45 & t46;
						{
							res = bsl_r(t47, x9, res);
							live = live & !t47;
						}
						t45 = t45 & live;
						if any(&t45) {
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t45 = t45 & t48;
						}
						if !any(&t45) { break; }
					}
					if any(&live) {
						loop {
							let t49 = words8(live);
							for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t50 = ix_on(live, t0);
							let t51 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t50, 200);
							let t52 = iota(0u32);
							let t53 = words8(t52);
							stj_u64(live, t51, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 24));
							let t54 = cat_w(lo(x2), Z8);
							let t55 = words8(t52);
							stj_u64(live, t54, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t55[j] as usize * 24));
							let t56 = words8(t52);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t56[j] as usize * 24));
							let t57: R<8> = R(core::array::from_fn(|r| vmulq_u32(t52[r], vdupq_n_u32(24))));
							let t58: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t52[r], vdupq_n_u32(24))));
							let t59 = cat_w(lo(t57), lo(t58));
							let t60 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t59;
							let t61 = cat_w(lo(t60), hi(t60));
							i6ca2dbef85233c18(l, lid0, live, x1b, x1i, 0u32, t61);
							if !(0i32 != 0) { break; }
						}
						x11 = i9f2ea8f352e68f8d(l, lid0, live, x4, x5, 30u32);
						let t62 = cne_r(x11, t13);
						let t63 = live & t62;
						if any(&t63) {
							let mut t64 = t63;
							loop {
								let t65 = splat64(((-1i32) as i64) as u64);
								x12 = i38ed46862e2b93bb(l, lid0, t64, x0b, x0i, x1b, x1i, x2, t65, x11, &mut (*x3));
								let t66 = cne_r(x12, t13);
								let t67 = t64 & t66;
								{
									res = bsl_r(t67, x12, res);
									live = live & !t67;
								}
								t64 = t64 & live;
								if any(&t64) {
									let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t64 = t64 & t68;
								}
								if !any(&t64) { break; }
							}
						}
						if any(&live) {
							x13 = i9f2ea8f352e68f8d(l, lid0, live, x4, x2, 27u32);
							let t69 = ceq_r(x13, t13);
							let t70 = live & t69;
							{
								res = bsl_r(t70, t13, res);
								live = live & !t70;
							}
							if any(&live) {
								let t71 = ia06d7e7037d79df0(l, lid0, live, x4, x13);
								let t72 = splat(23u32);
								let t73 = cne_r(t71, t72);
								let t74 = live & t73;
								if any(&t74) {
									let mut t75 = t74;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t75, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
										let t76 = splat(8u32);
										res = bsl_r(t75, t76, res);
										live = live & !t75;
										t75 = t75 & live;
										if any(&t75) {
											let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t75 = t75 & t77;
										}
										if !any(&t75) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = i51ed1dabe5a19435(l, lid0, live, x4, x13);
									let mut t78 = live;
									loop {
										let t79 = cne_r(x15, t13);
										t78 = t78 & t79;
										if !any(&t78) { break; }
										let mut t80 = Z8;
										let t81 = i90ac1a6ee9ffe6d1(l, lid0, t78, x4, x15);
										let t82 = !t81;
										let t83 = t78 & t82;
										if any(&t83) {
											t80 = t80 | t83;
										}
										let t84: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t78[r], live[r]), t80[r])));
										if any(&t84) {
											x16 = ia06d7e7037d79df0(l, lid0, t84, x4, x15);
											let t85 = splat(25u32);
											let t86 = ceq_r(x16, t85);
											let t87 = t84 & t86;
											if any(&t87) {
												let mut t88 = t87;
												loop {
													let t89 = ix_on(t88, t0);
													let t90 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t89, 200);
													x17 = i6095cfb36ad4e77b(l, lid0, t88, x0b, x0i, x1b, x1i, x2, x14, t90, x15, &mut (*x3));
													let t91 = cne_r(x17, t13);
													let t92 = t88 & t91;
													{
														res = bsl_r(t92, x17, res);
														live = live & !t92;
													}
													t88 = t88 & live;
													if any(&t88) {
														let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t88 = t88 & t93;
													}
													if !any(&t88) { break; }
												}
											}
											let t94 = t84 & !t86;
											if any(&t94) {
												let t95 = splat(26u32);
												let t96 = ceq_r(x16, t95);
												let t97 = t94 & t96;
												if any(&t97) {
													x18 = i9f2ea8f352e68f8d(l, lid0, t97, x4, x15, 33u32);
													let t98 = ceq_r(x18, t13);
													let t99 = t97 & t98;
													if any(&t99) {
														let mut t100 = t99;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t100, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
															let t101 = splat(9u32);
															res = bsl_r(t100, t101, res);
															live = live & !t100;
															t100 = t100 & live;
															if any(&t100) {
																let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t100 = t100 & t102;
															}
															if !any(&t100) { break; }
														}
													}
													let t103: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t80[r])));
													if any(&t103) {
														let t104 = ia06d7e7037d79df0(l, lid0, t103, x4, x18);
														let t105 = cne_r(t104, t85);
														let t106 = t103 & t105;
														if any(&t106) {
															let mut t107 = t106;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t107, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																let t108 = splat(10u32);
																res = bsl_r(t107, t108, res);
																live = live & !t107;
																t107 = t107 & live;
																if any(&t107) {
																	let t109 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t107 = t107 & t109;
																}
																if !any(&t107) { break; }
															}
														}
														let t110: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t103[r], live[r]), t80[r])));
														if any(&t110) {
															let mut t111 = t110;
															loop {
																let t112 = ix_on(t111, t0);
																let t113 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t112, 200);
																x19 = i6095cfb36ad4e77b(l, lid0, t111, x0b, x0i, x1b, x1i, x2, x14, t113, x18, &mut (*x3));
																let t114 = cne_r(x19, t13);
																let t115 = t111 & t114;
																{
																	res = bsl_r(t115, x19, res);
																	live = live & !t115;
																}
																t111 = t111 & live;
																if any(&t111) {
																	let t116 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t111 = t111 & t116;
																}
																if !any(&t111) { break; }
															}
														}
													}
												}
												let t117 = t94 & !t96;
												if any(&t117) {
													let t118 = splat(27u32);
													let t119 = ceq_r(x16, t118);
													let t120 = t117 & t119;
													if any(&t120) {
														x20 = i9f2ea8f352e68f8d(l, lid0, t120, x4, x15, 35u32);
														let t121 = ceq_r(x20, t13);
														let t122 = t120 & t121;
														if any(&t122) {
															let mut t123 = t122;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t123, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																let t124 = splat(11u32);
																res = bsl_r(t123, t124, res);
																live = live & !t123;
																t123 = t123 & live;
																if any(&t123) {
																	let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t123 = t123 & t125;
																}
																if !any(&t123) { break; }
															}
														}
														let t126: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t120[r], live[r]), t80[r])));
														if any(&t126) {
															loop {
																let t127 = words8(t126);
																for j in 0..32 { if t127[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t128 = ix_on(t126, t0);
																let t129 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t128, 200);
																let t130 = iota(0u32);
																let t131 = words8(t130);
																stj_u64(t126, t129, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t131[j] as usize * 48));
																let t132 = cat_w(lo(x2), Z8);
																let t133 = words8(t130);
																stj_u64(t126, t132, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t133[j] as usize * 48));
																let t134 = words8(t130);
																stj_u64(t126, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t134[j] as usize * 48));
																let t135 = splat64(((-1i32) as i64) as u64);
																let t136 = words8(t130);
																stj_u64(t126, t135, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t136[j] as usize * 48));
																let t137 = ix_on(t126, t0);
																let t138 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t137, 200);
																let t139 = words8(t130);
																stj_u64(t126, t138, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t139[j] as usize * 48));
																let t140 = ia2a85b24047262f8(l, lid0, t126, x0b, x0i, x20);
																let t141 = words8(t130);
																stj_u64(t126, t140, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t141[j] as usize * 48));
																let t142: R<8> = R(core::array::from_fn(|r| vmulq_u32(t130[r], vdupq_n_u32(48))));
																let t143: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t130[r], vdupq_n_u32(48))));
																let t144 = cat_w(lo(t142), lo(t143));
																let t145 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t144;
																let t146 = cat_w(lo(t145), hi(t145));
																i6ca2dbef85233c18(l, lid0, t126, x1b, x1i, 1u32, t146);
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t147 = t126;
															loop {
																let t148 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t147 = t147 & t148;
																if !any(&t147) { break; }
																let t149: u32;
																if ((x22) == (0u32)) {
																	t149 = 34u32;
																} else {
																	t149 = 36u32;
																}
																x23 = i9f2ea8f352e68f8d(l, lid0, t147, x4, x15, t149);
																let t150 = ceq_r(x23, t13);
																let t151 = t147 & t150;
																if any(&t151) {
																	let mut t152 = t151;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t152, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																		let t153 = splat(12u32);
																		res = bsl_r(t152, t153, res);
																		live = live & !t152;
																		t152 = t152 & live;
																		if any(&t152) {
																			let t154 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t152 = t152 & t154;
																		}
																		if !any(&t152) { break; }
																	}
																}
																let t155 = t147 & live;
																if any(&t155) {
																	loop {
																		let t156 = words8(t155);
																		for j in 0..32 { if t156[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t157 = ix_on(t155, t0);
																		let t158 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t157, 200);
																		let t159 = iota(0u32);
																		let t160 = words8(t159);
																		stj_u64(t155, t158, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t160[j] as usize * 48));
																		let t161 = cat_w(lo(x2), Z8);
																		let t162 = words8(t159);
																		stj_u64(t155, t161, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t162[j] as usize * 48));
																		let t163 = words8(t159);
																		stj_u64(t155, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t163[j] as usize * 48));
																		let t164 = splat64(((-1i32) as i64) as u64);
																		let t165 = words8(t159);
																		stj_u64(t155, t164, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t165[j] as usize * 48));
																		let t166 = splat64((x22 as i64) as u64);
																		let t167 = words8(t159);
																		stj_u64(t155, t166, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t167[j] as usize * 48));
																		let t168 = cat_w(lo(x23), Z8);
																		let t169 = words8(t159);
																		stj_u64(t155, t168, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t169[j] as usize * 48));
																		let t170: R<8> = R(core::array::from_fn(|r| vmulq_u32(t159[r], vdupq_n_u32(48))));
																		let t171: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t159[r], vdupq_n_u32(48))));
																		let t172 = cat_w(lo(t170), lo(t171));
																		let t173 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t172;
																		let t174 = cat_w(lo(t173), hi(t173));
																		i6ca2dbef85233c18(l, lid0, t155, x1b, x1i, 2u32, t174);
																		if !(0i32 != 0) { break; }
																	}
																	let mut t175 = t155;
																	loop {
																		x25 = ieba878a06f28fe39(l, lid0, t175, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t176 = cne_r(x25, t13);
																		let t177 = t175 & t176;
																		{
																			res = bsl_r(t177, x25, res);
																			live = live & !t177;
																		}
																		t175 = t175 & live;
																		if any(&t175) {
																			let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t175 = t175 & t178;
																		}
																		if !any(&t175) { break; }
																	}
																}
																let t179 = t147 & live;
																let t180 = x22;
																x22 = x22.wrapping_add(1u32);
																t147 = t147 & live;
															}
														}
													}
													let t181 = t117 & !t119;
													if any(&t181) {
														let mut t182 = t181;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t182, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
															let t183 = splat(13u32);
															res = bsl_r(t182, t183, res);
															live = live & !t182;
															t182 = t182 & live;
															if any(&t182) {
																let t184 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t182 = t182 & t184;
															}
															if !any(&t182) { break; }
														}
													}
												}
											}
											let t185: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t80[r])));
											if any(&t185) {
												let t186 = x14 + splat64(1i64 as u64);
												let t187 = x14;
												x14 = bsl_w(t185, t186, x14);
											}
										}
										let t188 = t78 & live;
										let t189 = id33a55ee11405020(l, lid0, t188, x4, x13, x15);
										x15 = bsl_r(t188, t189, x15);
										t78 = t78 & live;
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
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

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i18264efa02b95c6b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i184d4abef49fb8ac(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 24]; 32] {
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
	x2_8 = i003052df39505918(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i295a28542955cc84(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i184eaab9f5501838(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = id5833010f269c4c7(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = Z8;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `ix_rank`.
pub(super) unsafe fn i18f399acaa65fbfc(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z8;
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
		let mut t12: R<8> = t10;
		if any(&t11) {
			let t13 = id3da9da3a9ff49e7(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z8;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z8;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn i193587edbf2528fb(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		sta_u32(x1, t2, x0);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			sta_u32(x1, t6, t14);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<8> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<8> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				sta_u32(x1, t18, t31);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<8> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<8> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<8> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				sta_u32(x1, live, t50);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `row_is`.
pub(super) unsafe fn i1942302c377abcf3(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>, x3: R<8>) -> R<8> {
	let mut x4: u32 = 0;
	let mut x5 = Z8;
	let mut live = k;
	let mut res = Z8;
	x4 = 0u32;
	x5 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = i00526e397d2d571a(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i235fa5ae86875cdc(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = t0 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		let t10 = t0 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `ord_passes`.
pub(super) unsafe fn i197cfc02a2d88f23(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut x2: u64 = 0;
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
	x1 = Z8;
	x2 = 64u64;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x0);
				let mut x0_j: u32 = t3[j];
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				let mut x2_j: u64 = x2;
				loop {
					if !(x2_j < (x0_j as u64)) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x2_j = x2_j.wrapping_mul(16u64);
				}
				let mut t6 = words8(x1);
				t6[j] = x1_j as u32;
				x1 = regs8(t6);
			}
			break;
		}
		let t7: R<8> = lo(x0);
		let t8 = lt64(splat64(x2), cat_w(t7, Z8));
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `ord_place`.
pub(super) unsafe fn i1a4a5d774eda604e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<8>, x3: R<8>, x4: R<8>, x5: R<8>) -> R<8> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z8; 10];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<8> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<8> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<8> = lo(t7);
	let t9 = x1 + cat_w(t8, Z8);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z8;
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
		let mut t19 = Z8;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z8;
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
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<8> = lo(t33);
				let t35 = x1 + cat_w(t34, Z8);
				let t36 = lda_u32(t35, t29);
				let t37 = i8971834d03ebc437(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i1a6466a3b2b9f35b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i4beaff460365082e(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	ib7ba181c6b3f6e39(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	i96253a7312e72422(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i1a772e474caccd20(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = splat(3u32);
	let t4 = t2 & t3;
	let t5 = Z8;
	let t6 = ceq_r(t4, t5);
	let t7: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[r])));
	let t8 = live & t7;
	{
		let t9: R<8> = lo(x2);
		let t10 = x0 + x1;
		sta_u32(t10, t8, t9);
	}
	let t11 = live & !t7;
	{
		i8763654fc7a1477b(l, lid0, t11, x0, x1, x2, 32u32);
	}
}

/// `phase_gone`.
pub(super) unsafe fn i1a83d36922262ef7(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>, x3: R<8>) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z8; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = splat(24u32);
	let t10 = ifcdb611415f47ad9(l, lid0, live, t4, t9, t6, t8);
	let t11 = splat(4u32);
	let t12 = t11 * x3;
	let t13 = t10 + t12;
	let t14: R<8> = lo(t13);
	let t15 = t2 + cat_w(t14, Z8);
	x4 = lda_u32(t15, live);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x1b as *const u8, t16, 64);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 64);
	let t20 = t11 * x4;
	let t21 = t19 + t20;
	let t22: R<8> = lo(t21);
	let t23 = t17 + cat_w(t22, Z8);
	let t24 = lda_u32(t23, live);
	let t25 = if310d3620c6b14ea(l, lid0, live, x1b, x1i, t24);
	let t26 = iota(0u32);
	let t27 = ix_on(live, t26);
	x5_0 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t27, 24);
	let t28 = ix_on(live, t26);
	x5_16 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 24);
	let t29 = ix_on(live, t26);
	x5_20 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(20) as *const u8, t29, 24);
	x6 = x3 - x5_0;
	let t30 = cge_r(x6, x5_16);
	let t31 = live & t30;
	{
		live = live & !t31;
	}
	if any(&live) {
		let t32 = i8c5794eed8137f93(l, lid0, live, x2);
		let t33 = x5_20 + x6;
		let t34 = iae75badfc732159c(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		i801573016e8a5ee4(l, lid0, live, x2, t32, t33, 0u32, t34);
		let t35 = i8c5794eed8137f93(l, lid0, live, x2);
		let t36 = x5_20 + x6;
		let t37 = ix_on(live, t0);
		let t38 = ld_u64(x1b as *const u8, t37, 64);
		let t39 = ix_on(live, t0);
		let t40 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t39, 64);
		let t41 = t11 * x4;
		let t42 = t40 + t41;
		let t43: R<8> = lo(t42);
		let t44 = t38 + cat_w(t43, Z8);
		let t45 = lda_u32(t44, live);
		let t46 = cat_w(lo(t45), Z8);
		i801573016e8a5ee4(l, lid0, live, x2, t35, t36, 1u32, t46);
	}
}

/// `probe_open`.
pub(super) unsafe fn i1a89d5314b215124(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let mut x7 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i3ab814a9fa019e6a(l, lid0, live, t1, x1);
	let t3 = x0 + splat64(8u64);
	let t4: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words16(t3);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[32 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = x0 + splat64(84u64);
	let t8: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = x0 + splat64(88u64);
	let t13: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = x0 + splat64(104u64);
	let t17: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = x0 + splat64(108u64);
	let t21: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = x0 + splat64(96u64);
	let t23: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = live & t29;
	{
		live = live & !t30;
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64((t2.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t31, 64);
		let t33 = t32 + splat64(0u64);
		let t34 = lda_u8(t33, live);
		let t35 = x0 + splat64(92u64);
		let t36: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = live & t38;
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				let t43 = clt_r(x3, x4);
				t42 = t42 & t43;
				if !any(&t42) { break; }
				let t44 = x3 + x4;
				x5 = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1))));
				let t45 = x0 + splat64(92u64);
				let t46: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = icfcc48fd3f9f5ed6(l, lid0, t42, t2.as_ptr() as *const u8, 0u32, x5, t47);
				let t49 = x0 + splat64(72u64);
				let t50: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = t42 & t52;
				{
					let t54 = splat(1u32);
					let t55 = x5 + t54;
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = t42 & !t52;
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = x0 + splat64(96u64);
			let t58: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t59 = Z8;
			sta_u32(t57, t39, t59);
			let t60 = x0 + splat64(104u64);
			let t61: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32(t60, t39, x3);
			live = live & !t39;
		}
		if any(&live) {
			let t62 = x0 + splat64(92u64);
			let t63: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = i52207997a68f378a(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = live & t66;
			{
				live = live & !t67;
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = x0 + splat64(72u64);
				let t73: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i693936ebc1b6e442(l, lid0, live, t71, 0u64, t75, t74);
				x7 = i89334942ed23c3a8(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = x0 + splat64(96u64);
				let t78: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = x0 + splat64(100u64);
				let t81: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, 32u64 as u32);
				let t83: R<8> = lo(t82);
				let t84 = x0 + splat64(104u64);
				let t85: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = x0 + splat64(104u64);
				let t87: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: R<8> = lo(x7);
				let t90 = t88 + t89;
				let t91 = x0 + splat64(108u64);
				let t92: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn i1af1bc616ffec9dc(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z8; 2];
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

/// `kill_rank`.
pub(super) unsafe fn i1b24f01f846e490d(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z8;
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
		let mut t12: R<8> = t10;
		if any(&t11) {
			let t13 = ib6e45fe6506ea5c8(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z8;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z8;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i1bbc46fabca060e2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = Z8;
	let t4 = ceq_r(t2, t3);
	let t5: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = x0 + x1;
		sta_u64(t7, t6, x2);
	}
	let t8 = live & !t5;
	{
		i8763654fc7a1477b(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

/// `sk_add`.
pub(super) unsafe fn i1c04ad5caa32c3e5(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x7] = [Z8; 2];
	let [mut x3, mut x9] = [Z16; 2];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ie470f66fecb60874(l, lid0, live, x1);
	x4 = i26b8899bbd894cbb(l, lid0, live, x3);
	x5 = icdecb7ce71921e31(l, lid0, live, x3);
	let t0 = x0 + splat64(80u64);
	let t1: R<8> = lo(x4);
	let t2 = t0 + cat_w(t1, Z8);
	let t3 = lda_u8(t2, live);
	let t4 = splat(x5);
	let t5 = cgt_r(t4, t3);
	let t6 = t5 & live;
	if any(&t6) {
		let t7 = x0 + splat64(80u64);
		let t8: R<8> = lo(x4);
		let t9 = t7 + cat_w(t8, Z8);
		let t10 = splat((x5 as u8) as u32);
		sta_u8(t9, live, t10);
	}
	let t11 = x0 + splat64(8u64);
	let t12 = lda_u64(t11, live);
	let t13 = eq64(t12, splat64(3u64));
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = x0 + splat64(51536u64);
		let t16 = iddba0acdbad5ec7f(l, lid0, live, x4, x5);
		let t17: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r])));
		let t18: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r])));
		let t19 = cat_w(t17, t18);
		let t20 = t15 + t19;
		let t21 = lda_u32(t20, live);
		let t22 = splat(x2 as u32);
		let t23 = t21 + t22;
		sta_u32(t20, live, t23);
	}
	let t24 = splat64((x2 as i64) as u64);
	i363ca48f3b8439de(l, lid0, live, x0, x3, t24);
	let t25 = addrs_w(x0, live);
	let t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27 = t26 + splat64(x2);
	sta_u64(x0, live, t27);
	let t28 = x0 + splat64(8u64);
	let t29: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
	let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
	let t31 = eq64(t30, splat64(2u64));
	let t32 = t31 & live;
	if any(&t32) {
		let t33 = iea88410a21df8653(l, lid0, live, x0, x1, x2);
		if t33 {
			return;
		}
		i0413707e344e4ec6(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			let t34 = x0 + splat64(48u64);
			let t35: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(48u64 as u64 as usize));
			let t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
			let t37 = lt64(splat64(x6 as u64), t36);
			let t38 = t37 & live;
			if !any(&t38) { break; }
			let t39 = x0 + splat64(18768u64);
			let t40: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t41 = t39 + splat64((x6 as u64).wrapping_mul(16u64));
			let t42: [usize; 32] = core::array::from_fn(|j| t40[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t43 = t41 + splat64(0u64.wrapping_mul(8u64));
			let t44: [usize; 32] = core::array::from_fn(|j| t42[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
			let t46 = ne64(t45, splat64((-1i64) as u64));
			let t47 = x0 + splat64(18768u64);
			let t48: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t49 = t47 + splat64((x6 as u64).wrapping_mul(16u64));
			let t50: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t51 = t49 + splat64(1u64.wrapping_mul(8u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t50[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			let t54 = lt64s(splat64(0i64 as u64), t53);
			let t55 = t46 & t54;
			let t56 = t55 & live;
			if any(&t56) {
				let t57 = x0 + splat64(18768u64);
				let t58: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t59 = t57 + splat64((x6 as u64).wrapping_mul(16u64));
				let t60: [usize; 32] = core::array::from_fn(|j| t58[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t61 = t59 + splat64(0u64.wrapping_mul(8u64));
				let t62: [usize; 32] = core::array::from_fn(|j| t60[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t63 = ldj_u64(|j| (t62[j] as *const u8) as *const u8);
				let t64 = x0 + splat64(18768u64);
				let t65: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t66 = t64 + splat64((x6 as u64).wrapping_mul(16u64));
				let t67: [usize; 32] = core::array::from_fn(|j| t65[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t68 = t66 + splat64(1u64.wrapping_mul(8u64));
				let t69: [usize; 32] = core::array::from_fn(|j| t67[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
				i8e891b5dd652c2e4(l, lid0, live, x0, t63, t70);
			}
			let t71 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t72 = splat64(x2);
		i8e891b5dd652c2e4(l, lid0, live, x0, x1, t72);
		id9d1d6a7dbdbe4aa(l, lid0, live, x0);
	} else {
		let t73 = x0 + splat64(8u64);
		let t74: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
		let t75 = ldj_u64(|j| (t74[j] as *const u8) as *const u8);
		let t76 = eq64(t75, splat64(1u64));
		let t77 = t76 & live;
		if any(&t77) {
			let t78 = i24eb667f32a55013(l, lid0, live, x0, x1, x2);
			if t78 {
				return;
			}
			let t79 = i49c910f5b3ad1f9e(l, lid0, live, x1);
			let t80 = x0 + splat64(32u64);
			let t81: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(32u64 as u64 as usize));
			let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
			let t83 = lt64(t82, splat64(1024u64));
			x7 = t79 & t83;
			let t84 = x7 & live;
			if any(&t84) {
				i03b0e80c1ba447e1(l, lid0, live, x0);
			} else {
				i0413707e344e4ec6(l, lid0, live, x0);
			}
			x8 = 0u32;
			't85: loop {
				if !(x8 < 4096u32) { break; }
				't86: {
					let t87 = x0 + splat64(2384u64);
					let t88: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(2384u64 as u64 as usize));
					let t89 = t87 + splat64((x8 as u64).wrapping_mul(4u64));
					let t90: [usize; 32] = core::array::from_fn(|j| t88[j].wrapping_add((x8 as u64).wrapping_mul(4u64) as u64 as usize));
					let t91 = ldj_u32(|j| (t90[j] as *const u8) as *const u8);
					x9 = cat_w(lo(t91), Z8);
					let t92 = eq64(x9, splat64(0u64));
					let t93 = t92 & live;
					if any(&t93) {
						break 't86;
					}
					let t94 = x7 & live;
					if any(&t94) {
						let t95 = x0 + splat64(24u64);
						let t96: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t97 = ldj_u64(|j| (t96[j] as *const u8) as *const u8);
						let t98 = t97 + splat64((x8 as i64) as u64);
						i76d9df8845de5692(l, lid0, live, x0, t98, x9);
					} else {
						let t99 = x0 + splat64(24u64);
						let t100: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t101 = ldj_u64(|j| (t100[j] as *const u8) as *const u8);
						let t102 = t101 + splat64((x8 as i64) as u64);
						i8e891b5dd652c2e4(l, lid0, live, x0, t102, x9);
					}
				}
				let t103 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t104 = x7 & live;
			if any(&t104) {
				let t105 = iea88410a21df8653(l, lid0, live, x0, x1, x2);
			} else {
				let t106 = splat64(x2);
				i8e891b5dd652c2e4(l, lid0, live, x0, x1, t106);
				id9d1d6a7dbdbe4aa(l, lid0, live, x0);
			}
		} else {
			let t107 = x0 + splat64(8u64);
			let t108: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
			let t109 = ldj_u64(|j| (t108[j] as *const u8) as *const u8);
			let t110 = eq64(t109, splat64(0u64));
			let t111 = t110 & live;
			if any(&t111) {
				let t112 = i3aec422fb0d8957c(l, lid0, live, x0, x1, x2 as i64);
				let t113 = !t112;
				let t114 = t113 & live;
				if any(&t114) {
					icb8a892a71324a9e(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `atoms_find`.
pub(super) unsafe fn i1c54c3ed3edc5c92(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<16>) -> R<8> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x10 = Z8;
	let [mut x7, mut x8, mut x9] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = ia6ba1a02ead2eaf3(l, lid0, live, x0, 0u32);
	let t0 = ia6ba1a02ead2eaf3(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ia6ba1a02ead2eaf3(l, lid0, live, x0, 48u32);
	x6 = i07243da93d941e07(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & splat64(x5);
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = splat64(8u64) * x8;
		let t4 = splat64(x6) + t3;
		let t5 = cat_w(t1, t1);
		let t6 = t4 & t5;
		let t7 = splat64(a0 as usize as u64) + t6;
		x9 = lda_u64(t7, t1);
		let t8 = eq64(x9, splat64(0u64));
		let t9 = t1 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t1 & live;
		if any(&t11) {
			let t12: R<8> = lo(x9);
			let t13 = splat(1u32);
			x10 = t12 - t13;
			let t14 = x9 & splat64(18446744069414584320u64);
			let t15 = eq64(t14, x7);
			let t16: R<8> = lo(x10);
			let t17 = ge64(cat_w(t16, Z8), splat64(x3));
			let t18 = t15 & t17;
			let t19: R<8> = lo(x10);
			let t20 = lt64(cat_w(t19, Z8), splat64(x4));
			let t21 = t18 & t20;
			let t22 = t11 & t21;
			let mut t23: R<8> = t21;
			if any(&t22) {
				let t24: R<8> = lo(x10);
				let t25 = cat_w(t24, Z8) - splat64(x3);
				let t26 = i03e2dd0d610f39d0(l, lid0, t22, x0, t25, x1);
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = t11 & t23;
			{
				res = bsl_r(t27, x10, res);
				live = live & !t27;
			}
		}
		let t28 = t1 & live;
		let t29 = x8 + splat64(1u64);
		x8 = t29 & splat64(x5);
		t1 = t1 & live;
	}
	res
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i1cee105e20ee723a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `merge_xpasses_items_n`.
pub(super) unsafe fn i1ddf57e430045a42(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t18 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = ia844d1631f17b13c(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = t25 * t26;
		let t28 = splat(32u32);
		let t29 = ia844d1631f17b13c(l, lid0, t14, t22, t28, t27);
		let t30 = t20 + t29;
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `state_live`.
pub(super) unsafe fn i1de6765a1ff50949(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i184eaab9f5501838(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i3ab814a9fa019e6a(l, lid0, live, x0, x3);
		x4 = i052151a2b7a975b9(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any(&t5) { break; }
			let t7 = id5833010f269c4c7(l, lid0, t5, x0, x5);
			let t8 = i9f96d1cf1ba56fd4(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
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

/// `ix_of`.
pub(super) unsafe fn i1defd55ba1c63eef(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) -> [[u8; 200]; 32] {
	let mut x2 = [[0u8; 200]; 32];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = i4beaff460365082e(l, lid0, live, x0b, x0i);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i634b67ef59769b9f(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words8(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = i9dc62015e99a40eb(l, lid0, live, x1, t6);
	let t8 = words8(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = t10 + t11;
	let t13: R<8> = lo(t12);
	let t14 = x1 + cat_w(t13, Z8);
	let t15 = lda_u32(t14, live);
	let t16 = words8(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words8(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	loop {
		let t19 = ix_on(live, t3);
		let t20 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t19, 200);
		let t21 = ix_on(live, t3);
		let t22 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t21, 200);
		let t23 = clt_r(t20, t22);
		let t24 = t23 & live;
		if !any(&t24) { break; }
		let t25 = ix_on(live, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words8(t3);
		stj_u32(live, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i1ea98e98ed24dfbd(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: u64, x2: R<16>) -> R<16> {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z8; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [Z16; 6];
	let mut live = k;
	let mut res = Z16;
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, 32u64 as u32);
	x7 = lo(x6);
	let t0 = splat(18446744072069020081u64 as u32);
	x8 = x7 * t0;
	x9 = x5 ^ x8;
	x10 = R(core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x11 = x9 ^ x10;
	let t1 = splat(18446744071661406827u64 as u32);
	x12 = x11 * t1;
	x13 = R(core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))));
	x14 = x12 ^ x13;
	let t2 = splat(18446744072681074229u64 as u32);
	x15 = x14 * t2;
	x16 = R(core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x17 = x15 ^ x16;
	let t3 = splat(668265263u32);
	x18 = x17 * t3;
	x19 = R(core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	x20 = x18 ^ x19;
	x21 = cat_w(lo(x17), Z8);
	x22 = cat_w(lo(x20), Z8);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i1edbd17857f92c9f(l: &Launch, lid0: u32, x0: u32, mut x1: R<16>, x2: u32, x3: u32, arg8: *const u8) -> R<16> {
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
			    (arg8.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<8> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = i0c1a991f3ed19ee8(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i1f01a1df4c41b97e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i9d629a2c63ae4274(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = icd6e635f34d0715f(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = i974fc422fa7e0320(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = i8da356a93efcaff9(l, lid0, live, x0, x1, 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = i974fc422fa7e0320(l, lid0, live, x0, x1, 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i1f08edbabc1272e0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i1fea676fe4aa6359(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i9ca70abf4755cbd7(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i208733703cf6c2c5(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) -> [[u8; 200]; 32] {
	let mut x2 = [[0u8; 200]; 32];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = if446495c980f9979(l, lid0, live, x0b, x0i);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i634b67ef59769b9f(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words8(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = i9dc62015e99a40eb(l, lid0, live, x1, t6);
	let t8 = words8(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = t10 + t11;
	let t13: R<8> = lo(t12);
	let t14 = x1 + cat_w(t13, Z8);
	let t15 = lda_u32(t14, live);
	let t16 = words8(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words8(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t3);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t20, 200);
		let t22 = ix_on(t19, t3);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t22, 200);
		let t24 = clt_r(t21, t23);
		t19 = t19 & t24;
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words8(t3);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i20d9acc1c15a60b4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64) -> R<8> {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	x2 = 0u64;
	x2 = x1;
	x3 = x2.wrapping_add(40u64);
	x4 = ibbff54ff115a0baf(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i223666911282dc57(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z8; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z16; 54];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = Z8;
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
	x21 = cat_w(lo(x5), Z8);
	x22 = cat_w(lo(x6), Z8);
	let t2: R<8> = lo(x21);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<8> = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = x23 + splat64(1u64);
	let t6 = ia50f8f01f1558ab1(l, lid0, live, x24);
	x25 = cat_w(lo(t6), Z8);
	x26 = splat64(63u64) - x25;
	x27 = 1u64;
	let t7: R<8> = lo(x26);
	let t8 = t7 & t3;
	let t9: R<8> = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = x28 + splat64(18446744073709551615u64);
	let t10: R<8> = lo(x21);
	let t11 = t10 & t3;
	let t12: R<8> = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = x22 - x30;
	x32 = x21 + x26;
	x33 = x32 + splat64(18446744073709551614u64);
	let t13: R<8> = lo(x33);
	let t14 = t13 & t3;
	let t15: R<8> = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t16: R<8> = lo(x33);
	let t17 = t16 & t3;
	let t18: R<8> = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = x37 + splat64(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64(x36, 3u64 as u32);
	x40 = x4 + x39;
	let t19 = x40 + splat64(8u64);
	let t20 = x0 + t19;
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = lo(x8) & t21;
	x41 = cat_w(lo(t22), Z8);
	let t23 = ne64(x41, splat64(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r])));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = live & t25;
	if any(&t26) {
		x43 = x8 & splat64(18446744073709551614u64);
		x44 = x4 + x43;
		x45 = lo(x7);
		x46 = if87e5695d2ffb6c0(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = live & !t25;
	if any(&t27) {
		let t28 = x0 + x4;
		x48 = lda_u32(t28, t27);
		x10 = i4c99a37042755def(l, lid0, t27, x0, x4, x5, x6);
		let t29 = splat(4u32);
		let t30 = ceq_r(x48, t29);
		x49 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r])));
		let t31 = cne_r(x49, t24);
		let t32 = t31 & t27;
		if any(&t32) {
			let t33 = x0 + x10;
			x12 = lda_u32(t33, t27);
			x13 = cat_w(lo(x12), Z8);
			let t34 = x4 + splat64(4u64);
			let t35 = x0 + t34;
			x14 = lda_u32(t35, t27);
			let t36 = ceq_r(x14, t1);
			x50 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t36[r])));
			let t37 = cne_r(x50, t24);
			let t38 = t37 & t27;
			if any(&t38) {
				x51 = x13;
				x15 = x51;
			} else {
				let t39 = splat(18446744071562067968u64 as u32);
				let t40 = ceq_r(x14, t39);
				x52 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
				let t41 = cne_r(x52, t24);
				let t42 = t41 & t27;
				if any(&t42) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = x4 + x56;
					let t43 = x0 + x17;
					x57 = lda_u32(t43, t27);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t44 = t27;
					let mut t45 = Z8;
					loop {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t44 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t44[r], t45[r]), t46[r])));
						if !any(&t44) { break; }
						let mut t47 = Z8;
						let t48 = clt_r(x18, x19);
						x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t48[r])));
						let t49 = cne_r(x61, t24);
						let t50 = t44 & t49;
						if any(&t50) {
							x62 = x19 - x18;
							x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
							x64 = x18 + x63;
							x65 = cat_w(lo(x64), Z8);
							x66 = shl64(x65, 3u64 as u32);
							x67 = x17 + x66;
							let t51 = x67 + splat64(8u64);
							let t52 = x0 + t51;
							x68 = lda_u32(t52, t50);
							let t53 = cle_r(x68, x6);
							x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r])));
							x70 = x64 + t21;
							let t54 = cne_r(x69, t24);
							let mut t55 = Z8;
							let t56 = t50 & t54;
							let t57 = t50 & !t54;
							{
								t55 = bsl_r(t56, x70, t55);
							}
							{
								t55 = bsl_r(t57, x18, t55);
							}
							x71 = t55;
							let t58 = cne_r(x69, t24);
							let mut t59 = Z8;
							let t60 = t50 & t58;
							let t61 = t50 & !t58;
							{
								t59 = bsl_r(t60, x19, t59);
							}
							{
								t59 = bsl_r(t61, x64, t59);
							}
							x72 = t59;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t50, x73, x18);
							x19 = bsl_r(t50, x74, x19);
							t47 = t47 | t50;
						}
						let t62 = t44 & !t49;
						if any(&t62) {
							x75 = x18;
							x20 = bsl_r(t62, x75, x20);
							t45 = t45 | t62;
						}
					}
					x76 = cat_w(lo(x20), Z8);
					x77 = shl64(x76, 3u64 as u32);
					x78 = x17 + x77;
					let t63 = x78 + splat64(4u64);
					let t64 = x0 + t63;
					x79 = lda_u32(t64, t27);
					x80 = cat_w(lo(x79), Z8);
					x81 = shl64(x80, 32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t65 = x0 + x10;
			x86 = lda_u64(t65, t27);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `consolidate_open_inner`.
pub(super) unsafe fn i223761d74f756c04(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
		let t32 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i14dcb7a8e787edf1(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = i4beaff460365082e(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = if641a39680684fdd(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = t38 * t39;
		let t41 = i23ab1fbdaf8fc6fa(l, lid0, live, t33, t35, t40);
		i6bdb2167b1017e1d(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 3u32, arg5);
		let t42 = iac1e5aade7120a4a(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i1defd55ba1c63eef(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			ia6c20c89db116092(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `sk_sign`.
pub(super) unsafe fn i2283e16197af4ab3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(1u32);
	let t1 = lo(x0) & t0;
	let t2 = eq64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1i32 as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i22a9d386a3248188(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i22b455d85a3bd4a2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `live_row`.
pub(super) unsafe fn i230a6142e2dc6b5d(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = i3ab814a9fa019e6a(l, lid0, t0, t5, x3);
		x5 = i11aa185417c9843d(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = t0 & t7;
		let mut t9: R<8> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = ided964054830ca5e(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = t0 & t9;
		{
			res = bsl_r(t13, x5, res);
			live = live & !t13;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t16, 64);
		}
		let t17 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `clif_t_hop`.
pub(super) unsafe fn i232dc25ee781ba31(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i520caa401f923901(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = i564707fa4b421b4f(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 8) as *mut R<8>));
	let t6 = x2 + t1;
	res = i520caa401f923901(l, lid0, live, t5, t6);
	return res;
}

/// `src_get`.
pub(super) unsafe fn i235fa5ae86875cdc(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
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
			let t16 = i82fa59c1fe1c74d2(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = i00526e397d2d571a(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = live & !live;
	}
	res
}

