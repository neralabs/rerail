//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn ia918bcbb1a44b03c(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32, x3: u32) -> R<4> {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x14: u32 = 0;
	let mut x17: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x27: u64 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x52: u8 = 0;
	let mut x55: u64 = 0;
	let mut x56: u64 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let [mut x12, mut x18, mut x19, mut x20, mut x42, mut x45, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z2; 19];
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z4; 46];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x4 = 0u64;
	x5 = 0u32;
	x6 = 0u32;
	let t0 = splat64(0u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	let t1 = Z2;
	x12 = t1;
	x13 = t0;
	x14 = 0u32;
	x15 = t0;
	x16 = t0;
	x17 = 0u64;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5 as u64;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr((((x21 as u32) & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	let t2 = splat64(x24);
	let t3 = i0cfeab65699c236e(l, lid0, splat(u32::MAX), t2);
	x25 = cat_w(lo(t3), Z2);
	x26 = splat64(63u64) - x25;
	x27 = 1u64;
	let t4: R<2> = lo(x26);
	let t5 = splat(63u32);
	let t6 = t4 & t5;
	let t7: R<2> = lo(t6);
	x28 = shlv64(splat64(x27), t7);
	x29 = x28 + splat64(18446744073709551615u64);
	x30 = shl64(x29, (((x21 as u32) & 63u32) as u64) as u32);
	x31 = splat64(x22) - x30;
	x32 = splat64(x21) + x26;
	x33 = x32 + splat64(18446744073709551614u64);
	let t8: R<2> = lo(x33);
	let t9 = t8 & t5;
	let t10: R<2> = lo(t9);
	x34 = shrv64(x31, t10);
	x35 = shl64(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t11: R<2> = lo(x33);
	let t12 = t11 & t5;
	let t13: R<2> = lo(t12);
	x37 = shlv64(splat64(x27), t13);
	x38 = x37 + splat64(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64(x36, 3u64 as u32);
	x40 = splat64(x4) + x39;
	let t14 = x40 + splat64(8u64);
	let t15 = splat64(x0 as usize as u64) + t14;
	x8 = lda_u64(t15, splat(u32::MAX));
	let t16 = splat(1u32);
	let t17 = lo(x8) & t16;
	x41 = cat_w(lo(t17), Z2);
	let t18 = ne64(x41, splat64(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t19 = splat(0i32 as u32);
	let t20 = cne_r(x42, t19);
	if any(&t20) {
		x43 = x8 & splat64(18446744073709551614u64);
		x44 = splat64(x4) + x43;
		x45 = lo(x7);
		let t21: R<4>;
		let t22 = bits(&t20);
		let t23 = words4(x44);
		let t24 = words2(x45);
		let mut t25 = [0u32; 16];
		let mut t26 = t22;
		while t26 != 0 {
			let j = t26.trailing_zeros() as usize;
			t26 &= t26 - 1;
			let t27 = i0f651c2820ca0591(l, lid0, x0, (t23[8 + j] as u64) << 32 | t23[j] as u64, t24[j]);
			let t28: u64 = t27;
			t25[j] = t28 as u32;
			t25[8 + j] = (t28 >> 32) as u32;
		}
		t21 = regs4(t25);
		x46 = t21;
		x47 = x46;
		x9 = bsl_w(t20, x47, x9);
	}
	let t29 = !t20;
	if any(&t29) {
		x48 = (x0.wrapping_add(x4 as usize) as *const u32).read_unaligned();
		let t30: R<4>;
		let t31 = bits(&t29);
		if t31.count_ones() <= 2 {
			let mut t32 = [0u32; 16];
			let mut t33 = t31;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = splat64(x0 as usize as u64);
				let t35 = splat64(x4);
				let t36 = splat(x5);
				let t37 = splat(x6);
				let t38 = idfe89e68de9b5423(l, lid0, splat(u32::MAX), t34, t35, t36, t37);
				t32[j] = vgetq_lane_u32::<0>(t38[0]);
				t32[8 + j] = vgetq_lane_u32::<0>(t38[2]);
			}
			t30 = regs4(t32);
		} else {
			let t39 = splat64(x0 as usize as u64);
			let t40 = splat64(x4);
			let t41 = splat(x5);
			let t42 = splat(x6);
			t30 = idfe89e68de9b5423(l, lid0, t29, t39, t40, t41, t42);
		}
		x10 = t30;
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			let t43 = cat_w(t29, t29);
			let t44 = x10 & t43;
			let t45 = splat64(x0 as usize as u64) + t44;
			x12 = lda_u32(t45, t29);
			x13 = cat_w(lo(x12), Z2);
			x14 = (x0.wrapping_add(x4.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = ((x14 as i32) as i64) as u64;
					x56 = x55.wrapping_shl(3u64 as u32);
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add(x17 as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = splat(x60);
					let mut t46 = t29;
					let mut t47 = Z2;
					loop {
						let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t46 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t46[r], t47[r]), t48[r])));
						if !any(&t46) { break; }
						let mut t49 = Z2;
						let t50 = clt_r(x18, x19);
						x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r])));
						let t51 = cne_r(x61, t19);
						let t52 = t46 & t51;
						if any(&t52) {
							x62 = x19 - x18;
							x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
							x64 = x18 + x63;
							x65 = cat_w(lo(x64), Z2);
							x66 = shl64(x65, 3u64 as u32);
							x67 = splat64(x17) + x66;
							let t53 = x67 + splat64(8u64);
							let t54 = cat_w(t52, t52);
							let t55 = t53 & t54;
							let t56 = splat64(x0 as usize as u64) + t55;
							x68 = lda_u32(t56, t52);
							let t57 = splat(x6);
							let t58 = cle_r(x68, t57);
							x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t58[r])));
							x70 = x64 + t16;
							let t59 = cne_r(x69, t19);
							let mut t60 = Z2;
							let t61 = t52 & t59;
							let t62 = t52 & !t59;
							{
								t60 = bsl_r(t61, x70, t60);
							}
							{
								t60 = bsl_r(t62, x18, t60);
							}
							x71 = t60;
							let t63 = cne_r(x69, t19);
							let mut t64 = Z2;
							let t65 = t52 & t63;
							let t66 = t52 & !t63;
							{
								t64 = bsl_r(t65, x19, t64);
							}
							{
								t64 = bsl_r(t66, x64, t64);
							}
							x72 = t64;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t52, x73, x18);
							x19 = bsl_r(t52, x74, x19);
							t49 = t49 | t52;
						}
						let t67 = t46 & !t51;
						if any(&t67) {
							x75 = x18;
							x20 = bsl_r(t67, x75, x20);
							t47 = t47 | t67;
						}
					}
					x76 = cat_w(lo(x20), Z2);
					x77 = shl64(x76, 3u64 as u32);
					x78 = splat64(x17) + x77;
					let t68 = x78 + splat64(4u64);
					let t69 = cat_w(t29, t29);
					let t70 = t68 & t69;
					let t71 = splat64(x0 as usize as u64) + t70;
					x79 = lda_u32(t71, t29);
					x80 = cat_w(lo(x79), Z2);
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
			let t72 = cat_w(t29, t29);
			let t73 = x10 & t72;
			let t74 = splat64(x0 as usize as u64) + t73;
			x86 = lda_u64(t74, t29);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = bsl_w(t29, x88, x9);
	}
	res = x9;
	return res;
}

/// `item_digest`.
pub(super) unsafe fn iaa7fe858e8f59ab7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = id42bb18d0d495699(l, lid0, t0, x0b, x0i, x1, t3);
		let t5: R<4>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words4(x2);
			let t8 = words4(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64(0u64);
				let t12 = splat64((t7[8 + j] as u64) << 32 | t7[j] as u64);
				let t13 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t14 = i06d6c318889a1118(l, lid0, splat(u32::MAX), t11, 0u64, t12, t13);
				t9[j] = vgetq_lane_u32::<0>(t14[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t14[2]);
			}
			t5 = regs4(t9);
		} else {
			let t15 = splat64(0u64);
			t5 = i06d6c318889a1118(l, lid0, t0, t15, 0u64, x2, t4);
		}
		x2 = bsl_w(t0, t5, x2);
		let t16 = t0 & live;
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t18 = splat64(0u64);
	let t19 = splat64(24301u64);
	res = i06d6c318889a1118(l, lid0, live, t18, 0u64, x2, t19);
	return res;
}

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn iaa9f4487707189cf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 8];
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
	let [mut x11, mut x13, mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z2; 13];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x16, splat(u32::MAX));
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = x15_0 as u32;
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	x22 = i161e9e68252a271d(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..8 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t26 = iota(0u32);
		let t27 = words2(t26);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t27[j] as usize * 12));
		let t28 = words2(t26);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t28[j] as usize * 12));
		let t29 = words2(t26);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t29[j] as usize * 12));
		x25 = t0;
		let t30 = iota(x23);
		let t31 = splat(x22);
		let t32 = clt_r(t30, t31);
		let mut t33: R<2> = t32;
		if any(&t32) {
			let t34 = splat64(arg0 as usize as u64);
			let t35 = splat(x18);
			let t36 = i80154c83341df328(l, lid0, t32, t34, t35, t30);
			t33 = bsl_r(t32, t36, t33);
		}
		x26 = t33;
		if any(&x26) {
			let mut t37 = [0u8; 40];
			(t37.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t37.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t37.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t37.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t37.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t37.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t37.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t37.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t37.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t38 = i4649ef9e8ce9f34f(l, lid0, x26, arg0, t37.as_ptr(), t30, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = bsl_r(x26, t38, x25);
		}
		let t39 = splat(1u32);
		let t40 = x25 & t39;
		let t41: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t42 = t41 & t39;
		let t43 = t40 + t42;
		let t44: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
		let t45 = t44 & t39;
		x27 = t43 + t45;
		let t46 = splat(3u32);
		let t47 = x25 & t46;
		let t48 = cne_r(t47, t46);
		x28 = x26 & t48;
		let t49 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t26, 8);
		x29_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t26, 8);
		let mut t50 = Z2;
		let t51 = !x28;
		{
			t50 = bsl_r(x28, t39, t50);
		}
		{
			t50 = bsl_r(t51, t0, t50);
		}
		let t52 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t50, x9, x10, arg8);
		x30_0 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t26, 8);
		x30_4 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(4) as *const u8, t26, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			if !(x31 < 3u32) { break; }
			let t53: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))));
			let t54 = t53 & t39;
			let t55 = cne_r(t54, t0);
			if any(&t55) {
				let t56 = x19 + x29_0;
				let t57 = x32;
				x32 = x32 - t55;
				let t58 = t56 + t57;
				let t59 = ix_on(t55, t26);
				let t60 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t59, 12);
				let t61 = bits(&t55);
				if t61.count_ones() <= 2 {
					let t62 = words4(x16);
					let t63 = words2(t58);
					let t64 = words2(t60);
					let mut t65 = t61;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = splat64((((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8) as usize as u64);
						let t67 = splat(t63[j]);
						let t68 = splat64((t64[j] as usize).wrapping_mul(1) as u64);
						i616b75bd3178b45a(l, lid0, splat(u32::MAX), t66, t67, t68);
					}
				} else {
					let t69 = cat_w(lo(t60), Z2);
					i616b75bd3178b45a(l, lid0, t55, x16, t58, t69);
				}
			}
			let t70 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t71 = x20 + x30_0;
			let t72 = splat64(arg0 as usize as u64);
			let t73 = splat(x18);
			let t74 = splat(x15_20);
			let t75 = i28a850379607b0aa(l, lid0, x28, t72, t73, t30, t74);
			let t76 = bits(&x28);
			if t76.count_ones() <= 2 {
				let t77 = words4(x17);
				let t78 = words2(t71);
				let t79 = words4(t75);
				let mut t80 = t76;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = splat64((((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8) as usize as u64);
					let t82 = splat(t78[j]);
					let t83 = splat64((((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64) as u64);
					i616b75bd3178b45a(l, lid0, splat(u32::MAX), t81, t82, t83);
				}
			} else {
				i616b75bd3178b45a(l, lid0, x28, x17, t71, t75);
			}
		}
		x19 = x19 + x29_4;
		x20 = x20 + x30_4;
		x21 = x21.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		return;
	} else {
		let t84 = iota(x9);
		let t85 = cne_r(t84, t0);
		let t86 = live & t85;
		{
			live = live & !t86;
		}
		if any(&live) {
			let t87 = i1fb5dd69f104877c(l, lid0, live, x16, x19);
			let t88 = i1fb5dd69f104877c(l, lid0, live, x17, x20);
		}
	}
}

/// `phase_ixhash`.
pub(super) unsafe fn iaadd44f65a95b3eb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: *const u8, x3: R<2>) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(a0);
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	let t2 = ied74c4a31b290486(l, lid0, live, x0, x2, x4);
	let mut t3 = Z4;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat64(0u64);
		t3 = bsl_w(t4, t6, t3);
	}
	if any(&t5) {
		let mut t7x = [0u32; 8];
		let mut t7y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t0[r]); }
		for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
		let t8: R<2> = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
		let t9 = ix_on(t5, x4);
		let t10 = x2.wrapping_add(4usize) as *const u32;
		let mut t11 = Z2;
		let t12 = words2(t9);
		t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
		let t13: R<4>;
		let t14 = bits(&t5);
		if t14.count_ones() <= 2 {
			let t15 = words4(x0);
			let t16 = words2(t8);
			let t17 = words2(x4);
			let t18 = words2(t11);
			let mut t19 = [0u32; 16];
			let mut t20 = t14;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21: *const u8 = (x2.wrapping_add(24usize) as *const u8).wrapping_add((t17[j] as usize).wrapping_mul(32));
				let t22 = splat64((((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t23 = splat(a1);
				let t24 = splat(t16[j]);
				let t25 = splat64(t21 as usize as u64);
				let t26 = splat(t18[j]);
				let t27 = i926f3a69882c873f(l, lid0, splat(u32::MAX), t22, t23, t24, t25, t26);
				t19[j] = vgetq_lane_u32::<0>(t27[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t27[2]);
			}
			t13 = regs4(t19);
		} else {
			let t28 = splat(a1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
			let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
			let t31 = cat_w(t29, t30);
			let t32 = splat64(x2.wrapping_add(24usize) as usize as u64) + t31;
			let t33 = cat_w(lo(t32), hi(t32));
			t13 = i926f3a69882c873f(l, lid0, t5, x0, t28, t8, t33, t11);
		}
		t3 = bsl_w(t5, t13, t3);
	}
	let t34 = splat(8u32);
	let t35 = t34 * x3;
	let t36 = splat((x1.wrapping_add(20usize) as *const u32).read_unaligned());
	let t37 = t36 + t35;
	let t38 = words2(t37);
	stj_u64(live, t3, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
}

/// `text_next`.
pub(super) unsafe fn iab4c8dc05050ee53(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = Z2;
		return res;
	}
	let t0 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x3 = (a1.wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned() as u32;
	let mut t1: bool = !a2;
	if !t1 {
		t1 = x3 != 92u32;
	}
	if t1 {
		let t2: u32;
		if ((x3) < (128u32)) {
			t2 = 1u32;
		} else {
			let t3: u32;
			if ((x3) < (224u32)) {
				t3 = 2u32;
			} else {
				let t4: u32;
				if ((x3) < (240u32)) {
					t4 = 3u32;
				} else {
					t4 = 4u32;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		x4 = t2;
		(x2 as *mut u32).write_unaligned(x3);
		x5 = 1u32;
		loop {
			let mut t5: bool = x5 < x4;
			if t5 {
				t5 = (x1 as *const u32).read_unaligned() < a0;
			}
			if !t5 { break; }
			let t6 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
			(x2 as *mut u32).write_unaligned((x2 as *const u32).read_unaligned() | ((a1.wrapping_add((t6 as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(8u32.wrapping_mul(x5) as u32));
			let t7 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = splat(x4);
		return res;
	}
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		let t8 = splat(92u32);
		res = i3fafef5e32233440(l, lid0, live, t8, x2);
		return res;
	}
	let t9 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x6 = (a1.wrapping_add((t9 as u64) as usize) as *const u8).read_unaligned() as u32;
	let t10: u32 = match x6 { 34u32 => 0u32, 92u32 => 1u32, 110u32 => 2u32, 116u32 => 3u32, 114u32 => 4u32, 117u32 => 5u32, _ => 6u32 };
	't11: {
		if t10 <= 0u32 {
			let t12 = splat(34u32);
			res = i3fafef5e32233440(l, lid0, live, t12, x2);
			return res;
		}
		if t10 <= 1u32 {
			let t13 = splat(92u32);
			res = i3fafef5e32233440(l, lid0, live, t13, x2);
			return res;
		}
		if t10 <= 2u32 {
			let t14 = splat(10u32);
			res = i3fafef5e32233440(l, lid0, live, t14, x2);
			return res;
		}
		if t10 <= 3u32 {
			let t15 = splat(9u32);
			res = i3fafef5e32233440(l, lid0, live, t15, x2);
			return res;
		}
		if t10 <= 4u32 {
			let t16 = splat(13u32);
			res = i3fafef5e32233440(l, lid0, live, t16, x2);
			return res;
		}
		if t10 <= 5u32 {
			x7 = i26da74c4d2143b61(l, lid0, live, x0, x1);
			let t17 = splat(4294967295u32);
			let t18 = ceq_r(x7, t17);
			let mut t19 = Z2;
			let t20 = live & t18;
			let t21 = live & !t18;
			{
				t19 = bsl_r(t20, t17, t19);
			}
			if any(&t21) {
				let t22: R<2>;
				let t23 = bits(&t21);
				if t23.count_ones() <= 2 {
					let t24 = words2(x7);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = splat(t24[j]);
						let t28 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t27, x2);
						t25[j] = vgetq_lane_u32::<0>(t28[0]);
					}
					t22 = regs2(t25);
				} else {
					t22 = i3fafef5e32233440(l, lid0, t21, x7, x2);
				}
				t19 = bsl_r(t21, t22, t19);
			}
			res = t19;
			return res;
		}
		if t10 <= 6u32 {
			let t29 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_sub(1u32));
			let t30 = splat(92u32);
			res = i3fafef5e32233440(l, lid0, live, t30, x2);
			return res;
		}
	}
	res
}

/// `clif_rel_get`.
pub(super) unsafe fn iab76650fa0d73a8e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [Z2; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [Z4; 17];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x0 + splat64(x5.wrapping_add(144u64));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = x10 + splat64(8u64);
				let t10 = x0 + t9;
				x17 = lda_u32(t10, live);
				let t11 = x10 + splat64(144u64);
				let t12 = x0 + t11;
				x13 = lda_u64(t12, live);
				let t13 = clt_r(x6, x17);
				x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t13[r])));
				let t14 = ne64(x13, splat64(0u64));
				x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
				let t15 = x18 & x19;
				x20 = R(core::array::from_fn(|r| vandq_u32(t15[r], vdupq_n_u32(255))));
				let t16 = cne_r(x20, t4);
				let t17 = t16 & live;
				if any(&t17) {
					let t18 = x10 + splat64(4u64);
					let t19 = x0 + t18;
					x21 = lda_u32(t19, live);
					let t20 = splat(64u32);
					x22 = x21 & t20;
					let t21 = cne_r(x22, t0);
					let mut t22 = Z4;
					let t23 = live & t21;
					let t24 = live & !t21;
					{
						let t25 = splat64(x8);
						t22 = bsl_w(t23, t25, t22);
					}
					{
						t22 = bsl_w(t24, x10, t22);
					}
					x23 = t22;
					x24 = x23 + x13;
					let t26 = x10 + splat64(152u64);
					let t27 = x0 + t26;
					x25 = lda_u64(t27, live);
					let t28 = x10 + splat64(160u64);
					let t29 = x0 + t28;
					x26 = lda_u32(t29, live);
					let t30 = ne64(x25, splat64(0u64));
					x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r])));
					let t31 = clt_r(x6, x26);
					x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r])));
					let t32 = x27 & x28;
					x29 = R(core::array::from_fn(|r| vandq_u32(t32[r], vdupq_n_u32(255))));
					x30 = x10 + x25;
					let t33 = cne_r(x29, t4);
					let mut t34 = Z4;
					let t35 = live & t33;
					let t36 = live & !t33;
					{
						t34 = bsl_w(t35, x30, t34);
					}
					{
						t34 = bsl_w(t36, x24, t34);
					}
					x31 = t34;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = x6 - x12;
		x36 = x11 + splat64(40u64);
		x37 = i1a4f08b278c05ac4(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t37 = x0 + splat64(x5.wrapping_add(8u64));
		x39 = lda_u32(t37, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u64);
		let t38 = splat64(x41);
		x42 = i1a4f08b278c05ac4(l, lid0, live, x0, t38, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `sw_of`.
pub(super) unsafe fn iabc79fb61febd41e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> [[u8; 40]; 8] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [Z2; 9];
	let mut x3_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w(x3_0, live);
	let t1 = splat(320u32);
	let t2 = ibcacd1d7ecc3da61(l, lid0, live, t1);
	let t3 = splat(4194304u32);
	x4 = t2 + t3;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3_8 = x4;
	let t8 = splat(8u32);
	let t9 = t8 * x1;
	let t10 = x4 + t9;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = x5 + t6;
	let t12 = t8 * t11;
	let t13 = x4 + t12;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = iea78971b3326b1b8(l, lid0, live, x1);
	let t15 = splat(16u32);
	let t16 = t15 * t14;
	let t17 = x4 + t16;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = t8 * x2;
	let t19 = x4 + t18;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat(4u32);
	let t21 = t20 * x2;
	let t22 = x4 + t21;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = t20 * x2;
	let t24 = x4 + t23;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t24);
	x3_32 = x4;
	let mut t25 = [[0u8; 40]; 8];
	let t26 = words4(x3_0);
	let t27 = words2(x3_8);
	let t28 = words2(x3_12);
	let t29 = words2(x3_16);
	let t30 = words2(x3_20);
	let t31 = words2(x3_24);
	let t32 = words2(x3_28);
	let t33 = words2(x3_32);
	for j in 0..8 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t30[j]); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..8 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn iac376187baf0aa4f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i030a943bcd05b64a(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn iac870a8bd94bceb2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ida13d297446fe999(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn iac9fa283c5a82b22(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn iacc0376d5c03f15b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i1a3fb4dd00962ab8(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i58a26a0d6e011db3(l, lid0, live, x0, &mut (*x1), x2);
	res = t0 + t1;
	return res;
}

/// `intern_hash_inner`.
pub(super) unsafe fn iaef5ea952e00c74b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9, mut x13, mut x14] = [Z2; 4];
	let [mut x15, mut x16] = [Z4; 2];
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
		let t15 = if8296ff75c7aad60(l, lid0, live, arg0, arg1, arg2);
		let t16 = splat64(arg0 as usize as u64);
		let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = ia3e80698c8502d14(l, lid0, live, t16, t17);
		let t19 = if27bf974fa23f35c(l, lid0, live, t18);
		let t20 = iota(0u32);
		let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(168))));
		let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(168))));
		let t23 = cat_w(lo(t21), lo(t22));
		let t24 = splat64((t15.as_ptr() as *const u8) as usize as u64) + t23;
		let t25 = cat_w(lo(t24), hi(t24));
		let t26 = i2288ed412098fc2e(l, lid0, live, t25, x9);
		x13 = t0;
		x14 = t0;
		let t27 = ix_on(live, t20);
		let t28 = ld_u8((t26.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t27, 56);
		let t29 = tst_r(t28, t28);
		let t30 = live & t29;
		if any(&t30) {
			let t31: R<4>;
			let t32 = bits(&t30);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t36 = i9dea96b08d7ce4b8(l, lid0, splat(u32::MAX), t35);
					t33[j] = vgetq_lane_u32::<0>(t36[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t36[2]);
				}
				t31 = regs4(t33);
			} else {
				t31 = id00ef5a179b75f22(l, lid0, t30, t26.as_ptr() as *const u8, 0u32);
			}
			let t37: R<2>;
			let t38 = bits(&t30);
			if t38.count_ones() <= 2 {
				let t39 = words4(t31);
				let mut t40 = [0u32; 8];
				let mut t41 = t38;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t43: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t44 = splat64((t39[8 + j] as u64) << 32 | t39[j] as u64);
					let t45 = i0c9df1e9f611f822(l, lid0, splat(u32::MAX), t42, t43, t44);
					t40[j] = vgetq_lane_u32::<0>(t45[0]);
				}
				t37 = regs2(t40);
			} else {
				t37 = ia408b66265777437(l, lid0, t30, t19.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, t31);
			}
			x13 = bsl_r(t30, t37, x13);
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(x13, t46);
			let t48 = t30 & t47;
			if any(&t48) {
				let t49 = ix_on(t48, t20);
				let t50 = ld_u8((t26.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t49, 56);
				let t51 = tst_r(t50, t50);
				let mut t52 = Z2;
				let t53 = t48 & t51;
				let t54 = t48 & !t51;
				{
					t52 = bsl_r(t53, t46, t52);
				}
				{
					let t55 = splat(4294967294u32);
					t52 = bsl_r(t54, t55, t52);
				}
				x13 = bsl_r(t48, t52, x13);
			}
		}
		let t56 = ix_on(live, t20);
		let t57 = ld_u8((t26.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t56, 56);
		let t58 = tst_r(t57, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60: R<4>;
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 16];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t26.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t65 = i9dea96b08d7ce4b8(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[8 + j] = vgetq_lane_u32::<0>(t65[2]);
				}
				t60 = regs4(t62);
			} else {
				t60 = id00ef5a179b75f22(l, lid0, t59, (t26.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t66: R<2>;
			let t67 = bits(&t59);
			if t67.count_ones() <= 2 {
				let t68 = words4(t60);
				let mut t69 = [0u32; 8];
				let mut t70 = t67;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t72: *const u8 = ((t26.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t73 = splat64((t68[8 + j] as u64) << 32 | t68[j] as u64);
					let t74 = i0c9df1e9f611f822(l, lid0, splat(u32::MAX), t71, t72, t73);
					t69[j] = vgetq_lane_u32::<0>(t74[0]);
				}
				t66 = regs2(t69);
			} else {
				t66 = ia408b66265777437(l, lid0, t59, t19.as_ptr() as *const u8, 0u32, (t26.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t60);
			}
			x14 = bsl_r(t59, t66, x14);
			let t75 = splat(4294967295u32);
			let t76 = ceq_r(x14, t75);
			let t77 = t59 & t76;
			{
				x14 = bsl_r(t77, t75, x14);
			}
		}
		let t78 = splat64(arg0 as usize as u64);
		let t79 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = ia3e80698c8502d14(l, lid0, live, t78, t79);
		let t80 = addrs_w(x15, live);
		let t81: R<2> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(168))));
		let t82: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(168))));
		let t83 = cat_w(lo(t81), lo(t82));
		let t84 = splat64((t15.as_ptr() as *const u8) as usize as u64) + t83;
		let t85 = cat_w(lo(t84), hi(t84));
		x16 = i353a211a8494d5a8(l, lid0, live, t85, x9);
		let t86 = x15 + x16;
		sta_u32(t86, live, x13);
		let t87 = x16 + splat64(4u64);
		let t88 = x15 + t87;
		sta_u32(t88, live, x14);
	}
}

/// `probe_open`.
pub(super) unsafe fn iaf210669682bf0fe(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x7 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i4f33b62979af996e(l, lid0, live, t1, x1);
	let t3 = x0 + splat64(8u64);
	let t4: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words4(t3);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = x0 + splat64(84u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = x0 + splat64(88u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = x0 + splat64(104u64);
	let t17: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = x0 + splat64(108u64);
	let t21: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = x0 + splat64(96u64);
	let t23: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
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
		let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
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
				let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = ice2d56291c481414(l, lid0, t42, t2.as_ptr() as *const u8, 0u32, x5, t47);
				let t49 = x0 + splat64(72u64);
				let t50: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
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
			let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t59 = Z2;
			sta_u32(t57, t39, t59);
			let t60 = x0 + splat64(104u64);
			let t61: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32(t60, t39, x3);
			live = live & !t39;
		}
		if any(&live) {
			let t62 = x0 + splat64(92u64);
			let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = i44bfea0578488668(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t64);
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
				let t73: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i06d6c318889a1118(l, lid0, live, t71, 0u64, t75, t74);
				x7 = i37c083f6b0f441a1(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = x0 + splat64(96u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = x0 + splat64(100u64);
				let t81: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, 32u64 as u32);
				let t83: R<2> = lo(t82);
				let t84 = x0 + splat64(104u64);
				let t85: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = x0 + splat64(104u64);
				let t87: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: R<2> = lo(x7);
				let t90 = t88 + t89;
				let t91 = x0 + splat64(108u64);
				let t92: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `delta_sort_start`.
pub(super) unsafe fn iaf4556555507fd86(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = splat(64u32);
	sta_u32(t1, live, t2);
	let t3 = splat(4u32);
	let t4 = x1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x0 + cat_w(t5, Z2);
	let t7 = Z2;
	sta_u32(t6, live, t7);
}

/// `order_open_items_n`.
pub(super) unsafe fn iaff57c858157707c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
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

/// `text_utf8`.
pub(super) unsafe fn ib02b39ae344eb726(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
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
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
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
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				sta_u32(x1, t18, t31);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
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
				sta_u32(x1, live, t50);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `phase_ixoffs`.
pub(super) unsafe fn ib14df1659986a7f1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t1, 200);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let mut t5x = [0u32; 8];
	let mut t5y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..8 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4))]);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = t7 + t3;
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t8[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_rem(t9y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4))]);
	x7 = i6055575a4875edd9(l, lid0, live, x0, x2b, x2i, x5);
	let t10 = i3693d2357ac36d4b(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x8 = Z2;
		let t12 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t12, 200);
		let mut t13 = live;
		loop {
			let t14 = bits(&t13);
			if t14.count_ones() <= 2 {
				let mut t15 = t14;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = words2(x3);
					let mut x3_j: u32 = t16[j];
					let t17 = words2(x5);
					let mut x5_j: u32 = t17[j];
					let t18 = words2(x6);
					let mut x6_j: u32 = t18[j];
					let t19 = words2(x8);
					let mut x8_j: u32 = t19[j];
					let t20 = words2(x9);
					let mut x9_j: u32 = t20[j];
					let t21 = words2(x10);
					let mut x10_j: u32 = t21[j];
					let t22 = words2(x11);
					let mut x11_j: u32 = t22[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64) as u64).wrapping_add(188u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t23 = words2(x8);
					t23[j] = x8_j as u32;
					x8 = regs2(t23);
					let mut t24 = words2(x9);
					t24[j] = x9_j as u32;
					x9 = regs2(t24);
					let mut t25 = words2(x10);
					t25[j] = x10_j as u32;
					x10 = regs2(t25);
					let mut t26 = words2(x11);
					t26[j] = x11_j as u32;
					x11 = regs2(t26);
				}
				break;
			}
			let t27 = clt_r(x8, x9);
			t13 = t13 & t27;
			if !any(&t13) { break; }
			let t28 = x8 + x9;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t28[r], vdupq_n_s32(-1))));
			let t29 = iota(x1i);
			let t30 = ix_on(t13, t29);
			let t31 = ld_u64(x1b as *const u8, t30, 40);
			let t32 = ix_on(t13, t0);
			let t33 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t32, 200);
			let t34 = x5 * t33;
			let t35 = t34 + x10;
			let t36 = splat(4u32);
			let t37 = t36 * t35;
			let t38 = x3 + t37;
			let t39: R<2> = lo(t38);
			let t40 = t31 + cat_w(t39, Z2);
			x11 = lda_u32(t40, t13);
			let t41 = ix_on(t13, t29);
			let t42 = ld_u64(x1b as *const u8, t41, 40);
			let t43 = ix_on(t13, t29);
			let t44 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t43, 40);
			let t45 = splat(8u32);
			let t46 = t45 * x11;
			let t47 = t44 + t46;
			let t48: R<2> = lo(t47);
			let t49 = t42 + cat_w(t48, Z2);
			let t50 = lda_u64(t49, t13);
			let t51: R<2> = lo(t50);
			let t52 = ix_on(t13, t0);
			let t53 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t52, 200);
			let t54 = t53 - t3;
			let t55 = t51 & t54;
			let t56 = clt_r(t55, x6);
			let t57 = t13 & t56;
			{
				let t58 = x10 + t3;
				x8 = bsl_r(t57, t58, x8);
			}
			let t59 = t13 & !t56;
			{
				x9 = bsl_r(t59, x10, x9);
			}
		}
		let t60 = splat(32u32);
		let t61 = x7 + t60;
		let t62 = i1c43e472eaa43ec5(l, lid0, live, x0, t61, 4u32);
		let t63 = splat(4u32);
		let t64 = t63 * x6;
		let t65 = t62 + t64;
		let t66: R<2> = lo(t65);
		let t67 = x0 + cat_w(t66, Z2);
		sta_u32(t67, live, x8);
	}
}

/// `syms_n`.
#[inline]
pub(super) unsafe fn ib4d4ea5f521330a7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn ib5943c7806a6750c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `order_passes_again_inner`.
pub(super) unsafe fn ib59458a90c201dd6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ia64281cdbdba3f28(l, lid0, live, x9);
					}
					if t6 {
						i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i7a3e84b20c142a8a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z2;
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
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z2;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<2>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 8];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i8142e770eb11038e(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i8142e770eb11038e(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn ib6564e4a9565916e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7b7d65021b8a52f8(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `ix_rank`.
pub(super) unsafe fn ib7764f9b0ad3c25e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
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
					let t21 = i87952a2fbb15fc6b(l, lid0, splat(u32::MAX), x0, t19, t20);
					t17[j] = vgetq_lane_u32::<0>(t21[0]);
				}
				t13 = regs2(t17);
			} else {
				t13 = i87952a2fbb15fc6b(l, lid0, t11, x0, x6, x2);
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

/// `consolidate_ranges_items_n`.
pub(super) unsafe fn ib8b095692ea66a8a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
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
		let t22 = splat(8u32);
		let t23 = t16 + t22;
		let t24 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t25 = ix_on(t14, t4);
		let t26 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t25, 184);
		let t27: R<2>;
		let t28 = bits(&t14);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t32 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t31);
				t29[j] = t32;
			}
			t27 = regs2(t29);
		} else {
			t27 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t33 = t26 * t27;
		let t34: R<2>;
		let t35 = bits(&t14);
		if t35.count_ones() <= 2 {
			let t36 = words2(t23);
			let t37 = words2(t33);
			let mut t38 = [0u32; 8];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = splat(t36[j]);
				let t41 = splat(t37[j]);
				let t42 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t40, t41);
				t38[j] = vgetq_lane_u32::<0>(t42[0]);
			}
			t34 = regs2(t38);
		} else {
			t34 = i82ac3939e193989a(l, lid0, t14, t23, t33);
		}
		t12 = bsl_r(t14, t34, t12);
	}
	res = t12;
	return res;
}

/// `cands_of`.
pub(super) unsafe fn ib916457dd455f5b5(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [Z2; 5];
	let mut x5_16 = Z4;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i4078bf743bdd38fa(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i4078bf743bdd38fa(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = Z2;
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = t1 & t3;
		if !any(&t4) { break; }
		let t5 = splat64(arg0 as usize as u64);
		let t6 = i863d58e2cddbc513(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = i4a899bcd0288cc4e(l, lid0, splat(u32::MAX), x5_16);
		let t10 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), x5_16);
		let t11 = t9 - t10;
		x4 = x4 + t11;
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if a0 == 4294967295u32 { u32::MAX } else { 0 }), t13[r])));
	let mut t14 = Z2;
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
	let mut t20 = [[0u8; 24]; 8];
	let t21 = words2(x2_16);
	let t22 = words2(x2_20);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned(t22[j] != 0); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn ib916d68bcc2c1c3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	loop {
		let t0 = ge64(x2, splat64(128u64));
		let t1 = t0 & live;
		if !any(&t1) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = splat(1u32);
		let t6 = x1 + t5;
		let t7 = x1;
		x1 = t6;
		let t8: R<2> = lo(t7);
		let t9 = x0 + cat_w(t8, Z2);
		sta_u8(t9, live, t4);
		x2 = shr64(x2, 7u64 as u32);
	}
	let t10: R<2> = lo(x2);
	let t11: R<2> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<2> = lo(t14);
	let t16 = x0 + cat_w(t15, Z2);
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `runs_len`.
pub(super) unsafe fn ibac6f3f262721009(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = Z2;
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

/// `sk_end_few`.
pub(super) unsafe fn ibc9e5bb104e46178(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = ica40f2af5d38ade3(l, lid0, live, x1);
	x6 = ica40f2af5d38ade3(l, lid0, live, x1);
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
		let mut t18: R<2> = x6;
		if any(&t17) {
			let t19 = x0 + splat64(1360u64);
			let t20 = t19 + splat64((x7 as u64).wrapping_mul(16u64));
			let t21 = t20 + splat64(0u64.wrapping_mul(8u64));
			let t22 = lda_u64(t21, t17);
			let t23: R<2>;
			let t24 = bits(&t17);
			if t24.count_ones() <= 2 {
				let t25 = words4(t22);
				let mut t26 = [0u32; 8];
				let mut t27 = t24;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = splat64((((t25[8 + j] as u64) << 32 | t25[j] as u64) as i64) as u64);
					let t29 = ica40f2af5d38ade3(l, lid0, splat(u32::MAX), t28);
					t26[j] = vgetq_lane_u32::<0>(t29[0]);
				}
				t23 = regs2(t26);
			} else {
				t23 = ica40f2af5d38ade3(l, lid0, t17, t22);
			}
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t30 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t31 = x5 & live;
	if any(&t31) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			let t32 = x0 + splat64(2384u64);
			let t33 = t32 + splat64((x8 as u64).wrapping_mul(4u64));
			let t34 = Z2;
			sta_u32(t33, live, t34);
			let t35 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t36 = x0 + splat64(24u64);
		sta_u64(t36, live, x3);
		let t37 = x0 + splat64(32u64);
		let t38 = splat64(0u64);
		sta_u64(t37, live, t38);
		let t39 = x0 + splat64(40u64);
		sta_u64(t39, live, t38);
		x9 = 0u32;
		loop {
			let t40 = splat(x9);
			let t41 = clt_r(t40, x4);
			let t42 = t41 & live;
			if !any(&t42) { break; }
			let t43 = x0 + splat64(32u64);
			let t44 = lda_u64(t43, live);
			let t45 = x0 + splat64(1360u64);
			let t46 = t45 + splat64((x9 as u64).wrapping_mul(16u64));
			let t47 = t46 + splat64(1u64.wrapping_mul(8u64));
			let t48 = lda_u64(t47, live);
			let t49 = lt64s(splat64(0i64 as u64), t48);
			let mut t50 = Z2;
			let t51 = live & t49;
			let t52 = live & !t49;
			{
				let t53 = splat(1u32);
				t50 = bsl_r(t51, t53, t50);
			}
			{
				let t54 = Z2;
				t50 = bsl_r(t52, t54, t50);
			}
			let t55: R<2> = lo(t50);
			let t56 = t44 + cat_w(t55, Z2);
			sta_u64(t43, live, t56);
			let t57 = x0 + splat64(1360u64);
			let t58 = t57 + splat64((x9 as u64).wrapping_mul(16u64));
			let t59 = t58 + splat64(1u64.wrapping_mul(8u64));
			let t60 = lda_u64(t59, live);
			let t61: R<2> = lo(t60);
			let t62 = x0 + splat64(2384u64);
			let t63 = x0 + splat64(1360u64);
			let t64 = t63 + splat64((x9 as u64).wrapping_mul(16u64));
			let t65 = t64 + splat64(0u64.wrapping_mul(8u64));
			let t66 = lda_u64(t65, live);
			let t67 = t66 - x3;
			let t68: R<2> = lo(t67);
			let t69: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t68[r])));
			let t70: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t68[r])));
			let t71 = cat_w(t69, t70);
			let t72 = t62 + t71;
			sta_u32(t72, live, t61);
			let t73 = x0 + splat64(40u64);
			let t74 = lda_u64(t73, live);
			let t75 = x0 + splat64(1360u64);
			let t76 = t75 + splat64((x9 as u64).wrapping_mul(16u64));
			let t77 = t76 + splat64(1u64.wrapping_mul(8u64));
			let t78 = lda_u64(t77, live);
			let t79 = x0 + splat64(1360u64);
			let t80 = t79 + splat64((x9 as u64).wrapping_mul(16u64));
			let t81 = t80 + splat64(1u64.wrapping_mul(8u64));
			let t82 = lda_u64(t81, live);
			let t83 = t78 * t82;
			let t84 = t74 + t83;
			sta_u64(t73, live, t84);
			let t85 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t86 = i65de056d35d1b65a(l, lid0, live, x0, x1, x2);
		let t87 = x0 + splat64(8u64);
		let t88 = splat64(1u64);
		sta_u64(t87, live, t88);
		let t89 = x0 + splat64(16u64);
		let t90 = splat64(18446744073709551615u64);
		sta_u64(t89, live, t90);
	} else {
		let t91 = x6 & live;
		if any(&t91) {
			i588d315592b8772c(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				let t92 = splat(x10);
				let t93 = clt_r(t92, x4);
				let t94 = t93 & live;
				if !any(&t94) { break; }
				let t95 = x0 + splat64(1360u64);
				let t96 = t95 + splat64((x10 as u64).wrapping_mul(16u64));
				let t97 = t96 + splat64(0u64.wrapping_mul(8u64));
				let t98 = lda_u64(t97, live);
				let t99 = x0 + splat64(1360u64);
				let t100 = t99 + splat64((x10 as u64).wrapping_mul(16u64));
				let t101 = t100 + splat64(1u64.wrapping_mul(8u64));
				let t102 = lda_u64(t101, live);
				ic94eab34b068b6cd(l, lid0, live, x0, t98, t102);
				let t103 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t104 = i60c437e6c65d26b1(l, lid0, live, x0, x1, x2);
		} else {
			iebaad2b65e66b48b(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				let t105 = splat(x11);
				let t106 = clt_r(t105, x4);
				let t107 = t106 & live;
				if !any(&t107) { break; }
				let t108 = x0 + splat64(1360u64);
				let t109 = t108 + splat64((x11 as u64).wrapping_mul(16u64));
				let t110 = t109 + splat64(0u64.wrapping_mul(8u64));
				let t111 = lda_u64(t110, live);
				let t112 = x0 + splat64(1360u64);
				let t113 = t112 + splat64((x11 as u64).wrapping_mul(16u64));
				let t114 = t113 + splat64(1u64.wrapping_mul(8u64));
				let t115 = lda_u64(t114, live);
				ic309f8fa924bf7e3(l, lid0, live, x0, t111, t115);
				let t116 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t117 = splat64(x2);
			ic309f8fa924bf7e3(l, lid0, live, x0, x1, t117);
			i55c2d1c8e6dd5500(l, lid0, live, x0);
		}
	}
}

/// `r64`.
#[inline]
pub(super) unsafe fn ibcacd1d7ecc3da61(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `sk_decode_cleared`.
pub(super) unsafe fn ibcdbf6548d86d064(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = i6cc08e1f7e5344ca(l, lid0, live, x0, x1, x2, x3, 1i32 != 0);
	let t0 = !x4;
	let t1 = t0 & live;
	if any(&t1) {
		i6eb3ab090d767fc8(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `xctx`.
pub(super) unsafe fn ibceab667c14e2703(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 8] {
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12, mut x2_16] = [Z2; 3];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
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
	let mut t9 = [[0u8; 24]; 8];
	let t10 = words4(x2_0);
	let t11 = words2(x2_8);
	let t12 = words2(x2_12);
	let t13 = words2(x2_16);
	for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ibcf036bf75b3b2b5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 4160);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 4160);
	res = ifae7371b4c1011fc(l, lid0, live, t4, x1, x2);
	return res;
}

/// `text_next`.
pub(super) unsafe fn ibd3aaf17f8c667e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = live & t1;
	{
		let t3 = Z2;
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t5 = splat(1u32);
		let t6 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r])));
		let t11 = live & t10;
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = Z2;
				let t20 = t16 & t18;
				let t21 = t16 & !t18;
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = Z2;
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
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
				let t34 = t32 & t33;
				t30 = t30 & t34;
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t39;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t41 = t30 & live;
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = live & !t11;
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t44 = live & t43;
			if any(&t44) {
				let t45 = iccbc0c3bac0a0114(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = live & !t44;
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r])));
				let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r])));
				let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r])));
				let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r])));
				let t54: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r])));
				let t56 = t55;
				't57: {
					let t58: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z))));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = iccbc0c3bac0a0114(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = live & !t58;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1)))));
					if any(&t61) {
						let t62 = iccbc0c3bac0a0114(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = live & !t61;
					}
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2)))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = iccbc0c3bac0a0114(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = live & !t63;
					}
					let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3)))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = iccbc0c3bac0a0114(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = live & !t66;
					}
					let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4)))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = iccbc0c3bac0a0114(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = live & !t69;
					}
					let t72: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5)))));
					if any(&t72) {
						let t73 = i31ce074503fc427c(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = Z2;
						let t77 = t72 & t75;
						let t78 = t72 & !t75;
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = iccbc0c3bac0a0114(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = live & !t72;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6)))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t82 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t5;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t83 = iccbc0c3bac0a0114(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = live & !t80;
					}
				}
			}
		}
	}
	res
}

/// `clif_t_hop`.
pub(super) unsafe fn ibd647075d33c4e84(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = if09668606600aa7b(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 2) as *mut R<2>));
	let t6 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t5, t6);
	return res;
}

/// `merge_open_inner`.
pub(super) unsafe fn ibe256399ac545aa8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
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
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	i24c40516e951543a(l, lid0, t26.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t30 = iota(x9);
	let t31 = cne_r(t30, t0);
	let t32 = !t31;
	let mut t33: R<2> = t31;
	if any(&t32) {
		let t34: R<2>;
		let t35 = bits(&t32);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t39 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t38);
				t36[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = regs2(t36);
		} else {
			t34 = ie237a1a96c1a4737(l, lid0, t32, t26.as_ptr() as *const u8, 0u32);
		}
		t33 = bsl_r(t32, t34, t33);
	}
	{
		live = live & !t33;
	}
	if any(&live) {
		let t40 = splat64(arg0 as usize as u64);
		let t41 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t42 = i85bc70d2d1fc67db(l, lid0, live, t40, t41);
		let t43 = ix_on(live, t24);
		let t44 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t43, 40);
		let t45 = i57cae44a7d4446b8(l, lid0, live, t20.as_ptr() as *const u8, 0u32);
		let t46 = ix_on(live, t24);
		let t47 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t46, 184);
		let t48 = i85c279888c4e1613(l, lid0, live, t26.as_ptr() as *const u8, 0u32);
		let t49 = t47 * t48;
		let t50 = iabc79fb61febd41e(l, lid0, live, t42, t44, t49);
		i8a937bf0ad69e8e5(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x17, t50.as_ptr() as *const u8, 0u32, 2u32, arg5);
		let t51 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t51) {
			let t52 = i64bbb9076a6f9d24(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x17);
			i747f2d1e37c05c8d(l, lid0, live, x17, t52.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn ibe643e515a92f6c3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = ifbc28ab93f782049(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `layer_part_of`.
pub(super) unsafe fn ibe79bed9171ef447(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = i71591a01e8273231(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `rr_lang_name`.
pub(super) unsafe fn ibef4860cc9073cb2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [Z2; 6];
	let mut x6_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = t2 * x2;
	let t4 = splat(336u32);
	x4 = t4 + t3;
	let t5 = t2 * x3;
	x5 = x4 + t5;
	x6_0 = splat64((0usize as *const u8) as usize as u64);
	let t6 = addrs_w(x6_0, live);
	let t7 = Z2;
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13 = splat(1u32);
		let t14 = x1 - t13;
		let t15 = t2 * t14;
		let t16 = x4 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = x5 + t10;
	let t20 = t2 * x1;
	let t21 = x4 + t20;
	let t22: R<2> = lo(t21);
	let t23 = x0 + cat_w(t22, Z2);
	let t24 = lda_u32(t23, live);
	x6_12 = x5 + t24;
	x6_16 = 0i32 != 0;
	let mut t25 = [[0u8; 24]; 8];
	let t26 = words4(x6_0);
	let t27 = words2(x6_8);
	let t28 = words2(x6_12);
	for j in 0..8 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn ibf12e0dfc47d0513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `delta_wide`.
#[inline]
pub(super) unsafe fn ibf161c3f2e7476e8(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg5.wrapping_add((a0.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn ibfddc4ff35475197(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let mut x9 = [[0u8; 48]; 8];
	let [mut x8, mut x10] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i49da1b3b4a57f8cd(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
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
			let t5 = words2(live);
			for j in 0..8 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words2(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), Z2);
			let t12 = words2(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words2(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((-1i32) as i64) as u64);
			let t15 = words2(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words2(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words2(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let mut t19 = t18;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20: *const u8 = ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t21 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
					let t22 = splat64(t20 as usize as u64);
					i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t21, 1u32, t22);
				}
			} else {
				let t23 = iota(x1i);
				let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(136))));
				let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(136))));
				let t26 = cat_w(lo(t24), lo(t25));
				let t27 = splat64(x1b as usize as u64) + t26;
				let t28 = cat_w(lo(t27), hi(t27));
				let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48))));
				let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48))));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t31;
				let t33 = cat_w(lo(t32), hi(t32));
				i6876e7e4e970b30c(l, lid0, live, t28, 1u32, t33);
			}
			if !(0i32 != 0) { break; }
		}
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x5);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
				let t40 = splat(t36[j]);
				let t41 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t39, t40, 30u32);
				t37[j] = vgetq_lane_u32::<0>(t41[0]);
			}
			t34 = regs2(t37);
		} else {
			let t42 = iota(x0i);
			let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t42[r], vdupq_n_u32(200))));
			let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t42[r], vdupq_n_u32(200))));
			let t45 = cat_w(lo(t43), lo(t44));
			let t46 = splat64(x0b as usize as u64) + t45;
			let t47 = cat_w(lo(t46), hi(t46));
			t34 = i56b04a9eaa99a841(l, lid0, live, t47, x5, 30u32);
		}
		x10 = t34;
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x10, t48);
		let mut t50 = Z2;
		let t51 = live & t49;
		let t52 = live & !t49;
		{
			t50 = bsl_r(t51, t48, t50);
		}
		if any(&t52) {
			let t53 = ie25df74a6f076b6d(l, lid0, t52, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t50 = bsl_r(t52, t53, t50);
		}
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `delta_group_scan`.
pub(super) unsafe fn ic11b45f2b46008a3(l: &Launch, lid0: u32, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	loop {
		let t1 = splat(x7);
		let t2 = clt_r(t1, x2);
		if !any(&t2) { break; }
		x8 = x3.wrapping_add(x7);
		let t3 = iota(x8);
		let t4 = clt_r(t3, x2);
		let mut t5 = Z2;
		let t6 = !t4;
		{
			let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t8 = x1 + t7;
			let t9: R<2> = lo(t8);
			let t10 = x0 + cat_w(t9, Z2);
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x9 = t5;
		let t12 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t13 = iota(0u32);
		x10_0 = ld_u32((t12.as_ptr() as *const u8) as *const u8, t13, 8);
		x10_4 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 8);
		let t14 = clt_r(t3, x2);
		{
			let t15 = x6 + x10_0;
			let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t17 = x1 + t16;
			let t18: R<2> = lo(t17);
			let t19 = x0 + cat_w(t18, Z2);
			sta_u32(t19, t14, t15);
		}
		x6 = x6 + x10_4;
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn ic1f7197c677b08d5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = x1 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = t3 | t9;
	let t11 = live & t10;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x5);
			let t15 = clt_r(t14, x3);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words2(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = splat64((((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8) as usize as u64);
					let t23 = splat(t19[j]);
					let t24 = i3f58c4cdc71b408e(l, lid0, splat(u32::MAX), t22, t23, x5);
					t20[j] = vgetq_lane_u32::<0>(t24[0]);
				}
				t16 = regs2(t20);
			} else {
				t16 = i3f58c4cdc71b408e(l, lid0, t13, x0, x1, x5);
			}
			let t25 = x4 + splat64((x5 as u64).wrapping_mul(4u64));
			let t26 = lda_u32(t25, t13);
			let t27 = cne_r(t16, t26);
			let t28 = t13 & t27;
			{
				let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t13 & live;
			let t31 = x5;
			x5 = x5.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			let t32 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t32, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn ic227eeac31c379bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn ic2764825a4ac1ca0(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i07c9ed3a63b62322(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = live & !t3;
			t3 = t3 & live;
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = t3 & t5;
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = i232802f0db455027(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `digest_before`.
pub(super) unsafe fn ic282875e4227366c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i64061235876550ca(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = live & t0;
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = x3 + t7;
		let t9 = splat(1u32);
		let t10 = t8 - t9;
		let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6))));
		let t12 = splat(8u32);
		let t13 = t12 * t11;
		let t14 = t6 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t4 + cat_w(t15, Z2);
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = live & !t1;
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 40);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6))));
		let t24 = splat(8u32);
		let t25 = t24 * t23;
		let t26 = t22 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t20 + cat_w(t27, Z2);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 40);
		let t34 = t24 * x2;
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = t31 + cat_w(t36, Z2);
		let t38 = lda_u64(t37, live);
		let t39 = t29 + t38;
		res = bsl_w(live, t39, res);
		live = live & !live;
	}
	res
}

/// `sk_rank_put`.
pub(super) unsafe fn ic309f8fa924bf7e3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i7073a4a70e5df7c9(l, lid0, live, x1);
	let t0 = x0 + splat64(51536u64);
	let t1 = id3920262b53e903a(l, lid0, live, x3);
	let t2 = ifdc090c5cd4618af(l, lid0, live, x3);
	let t3 = if539e22d375b85b3(l, lid0, live, t1, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t0 + t6;
	let t8 = lda_u32(t7, live);
	let t9: R<2> = lo(x2);
	let t10 = t8 + t9;
	sta_u32(t7, live, t10);
}

/// `chunks_hold`.
pub(super) unsafe fn ic32376666e416898(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z4;
	x2 = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t0: R<2> = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<2> = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32))));
	let t6 = i7854d5b16008f027(l, lid0, live, x0, x1);
	let t7: R<2> = lo(t5);
	let t8 = cat_w(t7, Z2) * t6;
	res = t4 + t8;
	return res;
}

/// `reach`.
pub(super) unsafe fn ic39b5577d2f0ba3d(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = t0 & live;
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: R<2> = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = id4dc394187a5c3ac(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `sk_varint`.
pub(super) unsafe fn ic458e9564abea441(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	't1: loop {
		if !(x2 < 64u32) { break; }
		x3 = i2699c92794237580(l, lid0, live, x0);
		let t2 = splat(127u32);
		let t3 = x3 & t2;
		let t4: R<2> = lo(t3);
		let t5 = shl64(cat_w(t4, Z2), (x2 as u64) as u32);
		x1 = x1 | t5;
		let t6 = splat(128u32);
		let t7 = x3 & t6;
		let t8 = Z2;
		let t9 = ceq_r(t7, t8);
		let t10 = t9 & live;
		if any(&t10) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	let t11 = x0 + splat64(16u64);
	let t12 = words4(t11);
	let t13 = words2(live);
	for j in 0..8 { if t13[j] != 0 { ((((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as *mut u8).write_unaligned((0i32 != 0) as u8); } }
	res = t0;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ic54c08a21d158e23(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8f38d93e072e3152(l, lid0, live, x0, &mut (*x1), x2);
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

/// `docs_module`.
pub(super) unsafe fn ic5c2c3e00dec9560(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	res = lda_u64(t8, live);
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn ic5ed237f336de9ae(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i2a76591c8f9f602c(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ia49a949f22bb0a3f(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `part_of`.
pub(super) unsafe fn ic62212d0eea14a16(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18: R<2> = lo(t17);
		let t19 = t12 + cat_w(t18, Z2);
		let t20 = lda_u32(t19, t8);
		let t21 = i426bb44b974f3d47(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn ic65a01c882b55ec6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic854225e04112459(l, lid0, live, x0, x2, x3, x4);
	return res;
}

