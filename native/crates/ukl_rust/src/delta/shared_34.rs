//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_docs_inner`.
pub(super) unsafe fn ic5998b3cd168d2d8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x22, mut x24] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	let t15 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
	let t16 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z2;
	let t19 = ceq_r(t17, t18);
	let t20: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[r])));
	if any(&t20) {
		let t21: R<4>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = regs4(t23);
		let t27 = i617288eb7810a06e(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t28: R<2>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = regs2(t30);
			let t33 = splat(3u32);
			let t34 = t28 - t33;
			let t35 = splat(x20);
			let t36 = t34 + t35;
			let t37 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t36);
			let t38: R<4>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 16];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[8 + j] = vgetq_lane_u32::<0>(t43[2]);
			}
			t38 = regs4(t40);
			let t44: R<2>;
			let t45 = bits(&t20);
			let t46 = words4(t38);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t49, t50, (t46[8 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = regs2(t47);
			x22 = t44;
			let t52 = splat(4294967295u32);
			let t53 = ceq_r(x22, t52);
			let mut t54 = Z2;
			let t55 = t20 & t53;
			let t56 = t20 & !t53;
			{
				t54 = bsl_r(t55, t18, t54);
			}
			{
				t54 = bsl_r(t56, x22, t54);
			}
			let t57 = bits(&t20);
			if t57 != 0 {
			    let j = 31 - t57.leading_zeros() as usize;
			    (x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(words2(t54)[j]);
			}
			let t58 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t59 = i29b600bfa9ac520f(l, lid0, arg0, x16, x17, x13);
	x24 = t18;
	x25 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x26 = x9;
	loop {
		let t60 = iota(x26);
		let t61 = splat(x25);
		let t62 = clt_r(t60, t61);
		if !all(&t62) { break; }
		let t63 = ia6f2b339628e867c(l, lid0, splat(u32::MAX), t59.as_ptr(), x26);
		let mut t64 = Z2;
		let t65 = !t63;
		{
			let t66 = splat(1u32);
			t64 = bsl_r(t63, t66, t64);
		}
		{
			t64 = bsl_r(t65, t18, t64);
		}
		x24 = x24 + t64;
		x26 = x26.wrapping_add(x10);
	}
	let mut t67 = live;
	loop {
		let t68 = iota(x26);
		let t69 = splat(x25);
		let t70 = clt_r(t68, t69);
		t67 = t67 & t70;
		if !any(&t67) { break; }
		let t71: R<2>;
		let t72 = bits(&t67);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 8];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i54e2463060880eb8(l, lid0, t59.as_ptr(), x26.wrapping_add(j as u32));
				t73[j] = vgetq_lane_u32::<0>(t75[0]);
			}
			t71 = regs2(t73);
		} else {
			t71 = ia6f2b339628e867c(l, lid0, t67, t59.as_ptr(), x26);
		}
		let mut t76 = Z2;
		let t77 = t67 & t71;
		let t78 = t67 & !t71;
		{
			let t79 = splat(1u32);
			t76 = bsl_r(t77, t79, t76);
		}
		{
			t76 = bsl_r(t78, t18, t76);
		}
		let t80 = x24 + t76;
		x24 = bsl_r(t67, t80, x24);
		let t81 = t67 & live;
		x26 = x26.wrapping_add(x10);
	}
	let t82 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t82);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t83 = ceq_r(t17, t18);
		let t84 = live & t83;
		{
			let t85 = bits(&t84);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(words2(x24)[j]);
			}
		}
	}
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ic5c78929f8acc955(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied776bcf0e71166d(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `i128_of`.
pub(super) unsafe fn ic5cb638050d1e405(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `phase_stats`.
pub(super) unsafe fn ic5ce95876e6a5b0b(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z2; 7];
	let [mut x13, mut x14, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x7);
				let mut x7_j: u32 = t4[j];
				let t5 = words2(x8);
				let mut x8_j: u32 = t5[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t6 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x7);
				t7[j] = x7_j as u32;
				x7 = regs2(t7);
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x2i);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = lda_u32(t18, t1);
		let t20: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t21: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t22 = cat_w(lo(t20), lo(t21));
		let t23 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t22;
		let t24 = cat_w(lo(t23), hi(t23));
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t26: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t27 = cat_w(t25, t26);
		let t28 = t24 + t27;
		let t29 = lda_u32(t28, t1);
		let t30 = t19 * t29;
		let t31 = cge_r(x8, t30);
		t1 = t1 & t31;
		if !any(&t1) { break; }
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t38: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t43: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t48: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52 = t41 * t51;
		let t53 = x8 - t52;
		x8 = bsl_r(t1, t53, x8);
		let t54 = x7;
		x7 = x7 - t1;
	}
	let t55 = iota(x2i);
	let t56: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
	let t57: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t62: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 8];
	let mut t66y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t66x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(4 * r), t65[r]); }
	for j in 0..8 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0)), vld1q_u32(t66x.as_ptr().add(4))]);
	let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
	let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t73: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 8];
	let mut t77y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t77x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(4 * r), t76[r]); }
	for j in 0..8 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0)), vld1q_u32(t77x.as_ptr().add(4))]);
	let t78 = ceq_r(x7, t0);
	let mut t79 = Z2;
	let t80 = !t78;
	if any(&t78) {
		let t81: R<2>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 8];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t86 = id0f7700759e2e227(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = regs2(t83);
		} else {
			t81 = i59e1b4e9d550cef2(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = bsl_r(t78, t81, t79);
	}
	if any(&t80) {
		let t87: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
		let t88: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t93: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<2>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = words2(t96);
			let mut t100 = [0u32; 8];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = regs2(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = if7097fcf22841b78(l, lid0, t80, t103, t96);
		}
		t79 = bsl_r(t80, t97, t79);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105 = x10 + t104;
	let t106 = splat(1024u32);
	let t107 = t105 * t106;
	let t108 = clt_r(t107, x11);
	let mut t109 = Z2;
	let t110 = !t108;
	{
		let t111 = x10 + t104;
		let t112 = t111 * t106;
		t109 = bsl_r(t108, t112, t109);
	}
	{
		t109 = bsl_r(t110, x11, t109);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113 = x10 * t106;
	let t114 = iota(x4);
	x15 = t113 + t114;
	let mut t115 = live;
	loop {
		let t116 = clt_r(x15, x12);
		t115 = t115 & t116;
		if !any(&t115) { break; }
		let t117 = ceq_r(x7, t0);
		let mut t118 = Z4;
		let t119 = t115 & t117;
		let t120 = t115 & !t117;
		if any(&t119) {
			let t121 = i447eb7a72be9b80f(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = bsl_w(t119, t121, t118);
		}
		if any(&t120) {
			let t122: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
			let t123: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t128: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<4>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = words2(t131);
				let t135 = words2(x15);
				let t136 = words2(x9);
				let mut t137 = [0u32; 16];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					t137[j] = vgetq_lane_u32::<0>(t139[0]);
					t137[8 + j] = vgetq_lane_u32::<0>(t139[2]);
				}
				t132 = regs4(t137);
			} else {
				let t140 = splat64(x0 as usize as u64);
				t132 = i947fcedc5fa78b41(l, lid0, t120, t140, t131, x15, x9);
			}
			t118 = bsl_w(t120, t132, t118);
		}
		x16 = t118;
		let t141 = lt64s(x16, x13);
		let mut t142 = Z4;
		let t143 = t115 & t141;
		let t144 = t115 & !t141;
		{
			t142 = bsl_w(t143, x16, t142);
		}
		{
			t142 = bsl_w(t144, x13, t142);
		}
		x13 = bsl_w(t115, t142, x13);
		let t145 = lt64s(x14, x16);
		let mut t146 = Z4;
		let t147 = t115 & t145;
		let t148 = t115 & !t145;
		{
			t146 = bsl_w(t147, x16, t146);
		}
		{
			t146 = bsl_w(t148, x14, t146);
		}
		x14 = bsl_w(t115, t146, x14);
		let t149 = t115 & live;
		let t150 = splat(x5);
		x15 = x15 + t150;
	}
	x13 = i24871e9c6b1eb006(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i24871e9c6b1eb006(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t151 = cne_r(t114, t0);
		let t152 = live & t151;
		{
			live = live & !t152;
		}
		if any(&live) {
			let t153 = iota(x1i);
			let t154 = ix_on(live, t153);
			let t155 = ld_u64(x1b as *const u8, t154, 104);
			let t156 = ix_on(live, t153);
			let t157 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t156, 104);
			let t158 = splat(16u32.wrapping_mul(x3));
			let t159 = t157 + t158;
			let t160: R<2> = lo(t159);
			let t161 = t155 + cat_w(t160, Z2);
			sta_u64(t161, live, x13);
			let t162 = ix_on(live, t153);
			let t163 = ld_u64(x1b as *const u8, t162, 104);
			let t164 = ix_on(live, t153);
			let t165 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t164, 104);
			let t166 = splat(16u32.wrapping_mul(x3));
			let t167 = t165 + t166;
			let t168 = splat(8u32);
			let t169 = t167 + t168;
			let t170: R<2> = lo(t169);
			let t171 = t163 + cat_w(t170, Z2);
			sta_u64(t171, live, x14);
		}
	}
}

/// `cache_index_one`.
pub(super) unsafe fn ic5d8ae5b97cc6aea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = words2(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words2(x7);
				t11[j] = x7_j as u32;
				x7 = regs2(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13 = t12 * x7;
		let t14 = splat(x3);
		let t15 = t14 + t13;
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z2;
		let t19 = cne_r(t17, t18);
		t7 = t7 & t19;
		if !any(&t7) { break; }
		let t20 = splat(1u32);
		let t21 = x7 + t20;
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23 = t21 & t22;
		x7 = bsl_r(t7, t23, x7);
	}
	let t24 = splat(4u32);
	let t25 = t24 * x7;
	let t26 = splat(x3);
	let t27 = t26 + t25;
	let t28 = splat(x1);
	let t29 = words2(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_vput`.
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `ch_next_step`.
pub(super) unsafe fn ic5e006752864de91(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: bool, x4: R<4>, x5: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x6, mut x10] = [Z2; 2];
	let [mut x7, mut x8, mut x11, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = splat(4294967295u32);
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	let t2 = idb88899c82cb6d22(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x10 = ifa0fd9df13f4070d(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = cne_r(x10, t0);
		t3 = t3 & t4;
		if !any(&t3) { break; }
		let mut t5 = Z2;
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a0);
		let t8 = splat(2u32);
		x11 = ib22974c45b223b2c(l, lid0, t3, t6, t7, x10, t8);
		let t9 = splat(3u32);
		x12 = ib22974c45b223b2c(l, lid0, t3, t6, t7, x10, t9);
		let mut t10 = splat(if !x3 { u32::MAX } else { 0 });
		if (!(x3)) {
			let t11: R<2>;
			let t12 = bits(&t3);
			if t12.count_ones() <= 2 {
				let t13 = words4(x4);
				let t14 = words4(x5);
				let t15 = words4(x11);
				let t16 = words4(x12);
				let mut t17 = [0u32; 8];
				let mut t18 = t12;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i71fc5231e12c376c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t11 = regs2(t17);
			} else {
				t11 = ic715c7a72311d0df(l, lid0, t3, x4, x5, x11, x12);
			}
			t10 = !t11;
		}
		let t20 = t3 & t10;
		if any(&t20) {
			t5 = t5 | t20;
		}
		let t21: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t5[r])));
		if any(&t21) {
			let t22 = ceq_r(x6, t0);
			let t23 = t21 & !t22;
			let mut t24: R<2> = t22;
			if any(&t23) {
				let t25: R<2>;
				let t26 = bits(&t23);
				if t26.count_ones() <= 2 {
					let t27 = words4(x11);
					let t28 = words4(x12);
					let t29 = words4(x7);
					let t30 = words4(x8);
					let mut t31 = [0u32; 8];
					let mut t32 = t26;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i71fc5231e12c376c(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, ((t28[8 + j] as u64) << 32 | t28[j] as u64) as i64, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as i64, ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64);
						t31[j] = if t33 { u32::MAX } else { 0 };
					}
					t25 = regs2(t31);
				} else {
					t25 = ic715c7a72311d0df(l, lid0, t23, x11, x12, x7, x8);
				}
				t24 = bsl_r(t23, t25, t24);
			}
			let t34 = t21 & t24;
			{
				x6 = bsl_r(t34, x10, x6);
				x7 = bsl_w(t34, x11, x7);
				x8 = bsl_w(t34, x12, x8);
			}
		}
		let t35 = t3 & live;
		let t36 = ifa0fd9df13f4070d(l, lid0, t35, t2.as_ptr() as *const u8, 0u32);
		x10 = bsl_r(t35, t36, x10);
	}
	res = x6;
	return res;
}

/// `seq_line`.
pub(super) unsafe fn ic63f7646e8e2e8e9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 184);
	let t3 = clt_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 184);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 184);
		let t12 = t9 + t11;
		let t13 = clt_r(x1, t12);
		let mut t14 = Z2;
		let t15 = t6 & t13;
		let t16 = t6 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(2u32);
			t14 = bsl_r(t16, t18, t14);
		}
		t4 = bsl_r(t6, t14, t4);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 184);
	let t21 = clt_r(x1, t20);
	let mut t22 = Z2;
	let t23 = live & t21;
	let t24 = live & !t21;
	{
		let t25 = Z2;
		t22 = bsl_r(t23, t25, t22);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 184);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 184);
		let t30 = t27 + t29;
		let t31 = clt_r(x1, t30);
		let mut t32 = Z2;
		let t33 = t24 & t31;
		let t34 = t24 & !t31;
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 184);
			let t37 = x1 - t36;
			t32 = bsl_r(t33, t37, t32);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 184);
			let t40 = x1 - t39;
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 184);
			let t43 = t40 - t42;
			t32 = bsl_r(t34, t43, t32);
		}
		t22 = bsl_r(t24, t32, t22);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 184);
	let t46 = splat(2u32);
	let t47 = ceq_r(t45, t46);
	let mut t48 = Z2;
	let t49 = live & t47;
	let t50 = live & !t47;
	{
		let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((12u32 & 31) as i32))));
		t48 = bsl_r(t49, t51, t48);
	}
	{
		let t52 = Z2;
		t48 = bsl_r(t50, t52, t48);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 184);
	let t55 = ceq_r(t54, t46);
	let mut t56 = Z2;
	let t57 = live & t55;
	let t58 = live & !t55;
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 184);
		let t61 = t60 - x4_16;
		let t62: R<2>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = words2(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = regs2(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i3fbb7c903d16894b(l, lid0, t57, t68, t61);
		}
		t56 = bsl_r(t57, t62, t56);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 184);
		t56 = bsl_r(t58, t70, t56);
	}
	x4_20 = t56;
	let t71: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4_16[r], vdupq_n_s32(-7))));
	x4_24 = i9dc3d0eee19dc4fc(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = words2(x4_0);
	let t74 = words2(x4_4);
	let t75 = words2(x4_8);
	let t76 = words2(x4_12);
	let t77 = words2(x4_16);
	let t78 = words2(x4_20);
	let t79 = words2(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `sk_log2_q30`.
pub(super) unsafe fn ic645b279058938e3(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i99da79998611ed9f(l, lid0, live, x0);
	x1 = 63u64.wrapping_sub(t0 as u64);
	x2 = x0.wrapping_shl(30u64 as u32).wrapping_shr(x1 as u32);
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		x2 = x2.wrapping_mul(x2).wrapping_shr(30u64 as u32);
		x3 = x3.wrapping_shl(1u64 as u32);
		if ((x2) >= ((1u64).wrapping_shl((31u64) as u32))) {
			x2 = x2.wrapping_shr(1u64 as u32);
			x3 = x3 | 1u64;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x1.wrapping_shl(30u64 as u32) | x3;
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

/// `consolidate_sketch_inner`.
pub(super) unsafe fn ic683f0d483051cef(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i2eb8f2a86aab16ba(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `delta_sort_to`.
pub(super) unsafe fn ic69443f126937187(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `probe_price`.
pub(super) unsafe fn ic710de0741d355c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64, x3: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x8] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x5, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x5);
		x7 = (x2 as u32) & 15u32;
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8 = tst_r(t7, t7);
		let mut t9 = Z2;
		let t10 = t0 & t8;
		let t11 = t0 & !t8;
		if any(&t10) {
			let mut t12 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t13 = ix_on(t10, t5);
				let t14 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t13, 80);
				let t15 = t14 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64);
				let t16 = lda_u64(t15, t10);
				t12 = ne64(t16, splat64(0u64));
			}
			let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t12[r])));
			t9 = bsl_r(t10, t17, t9);
		}
		if any(&t11) {
			let t18: R<2>;
			let t19 = bits(&t11);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 8];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t23 = i9d3d6e130e646e21(l, lid0, splat(u32::MAX), t22, x2, x3);
					t20[j] = if t23 { u32::MAX } else { 0 };
				}
				t18 = regs2(t20);
			} else {
				let t24 = splat64(x2);
				let t25 = splat(x3);
				t18 = i716590d17d40a01a(l, lid0, t11, t4.as_ptr() as *const u8, 0u32, t24, t25);
			}
			let t26: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
			t9 = bsl_r(t11, t26, t9);
		}
		x8 = tst_r(t9, t9);
		let mut t27 = Z4;
		let t28 = t0 & x8;
		let t29 = t0 & !x8;
		{
			let t30 = splat64(1u64);
			t27 = bsl_w(t28, t30, t27);
		}
		if any(&t29) {
			let t31 = ix_on(t29, t5);
			let t32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t31, 80);
			let t33 = ix_on(t29, t5);
			let t34 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t33, 80);
			let t35 = t32 - t34;
			let t36 = cat_w(lo(t35), Z2);
			t27 = bsl_w(t29, t36, t27);
		}
		let t37 = x4 + t27;
		x4 = bsl_w(t0, t37, x4);
		let t38 = ix_on(t0, t5);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t38, 80);
		let t39 = t0 & live;
	}
	res = x4;
	return res;
}

/// `ch_before`.
#[inline]
pub(super) unsafe fn ic715c7a72311d0df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = lt64s(x0, x2);
	let t1 = eq64(x0, x2);
	let t2 = lt64s(x1, x3);
	let t3 = t1 & t2;
	res = t0 | t3;
	return res;
}

/// `parts_get`.
#[inline]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `layer_entry`.
#[inline]
pub(super) unsafe fn ic74a0ba20f882411(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn ic7522f5274724e6c(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = t1 & live;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4 = clt_r(x0, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
		let t7 = splat(192u32);
		let t8 = t7 | t6;
		let t9 = splat(63u32);
		let t10 = x0 & t9;
		let t11 = t0 | t10;
		let t12: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vdupq_n_s32((8u32 & 31) as i32))));
		let t13 = t8 | t12;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t13, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15 = clt_r(x0, t14);
	let t16 = t15 & live;
	if any(&t16) {
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
		let t18 = splat(224u32);
		let t19 = t18 | t17;
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
		let t21 = splat(63u32);
		let t22 = t20 & t21;
		let t23 = t0 | t22;
		let t24: R<2> = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32((8u32 & 31) as i32))));
		let t25 = t19 | t24;
		let t26 = x0 & t21;
		let t27 = t0 | t26;
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((16u32 & 31) as i32))));
		let t29 = t25 | t28;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t29, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 3u32;
		return res;
	}
	let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
	let t31 = splat(240u32);
	let t32 = t31 | t30;
	let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t34 = splat(63u32);
	let t35 = t33 & t34;
	let t36 = t0 | t35;
	let t37: R<2> = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t38 = t32 | t37;
	let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
	let t40 = t39 & t34;
	let t41 = t0 | t40;
	let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32((16u32 & 31) as i32))));
	let t43 = t38 | t42;
	let t44 = x0 & t34;
	let t45 = t0 | t44;
	let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32((24u32 & 31) as i32))));
	let t47 = t43 | t46;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	res = 4u32;
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn ic7aab19cdb1ec431(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z2;
	let t3 = cne_r(t1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		t4 = bsl_r(t6, x2, t4);
	}
	res = t4;
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn ic7cfba02c40bfdae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `text_same`.
pub(super) unsafe fn ic8393712a0f7cce7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: i32 = 0;
	let mut x5: i32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i1f71eeb1ac36348e(l, lid0, live, x0);
	let t1 = i1f71eeb1ac36348e(l, lid0, live, x1);
	't2: loop {
		if !true { break; }
		x4 = i230608452341d22c(l, lid0, live, t0.as_ptr());
		x5 = i230608452341d22c(l, lid0, live, t1.as_ptr());
		if ((x4) != (x5)) {
			res = 0i32 != 0;
			return res;
		}
		if ((x4) < (0i32)) {
			res = x4 == (-1i32);
			return res;
		}
	}
	res
}

/// `rr_number`.
pub(super) unsafe fn ic84b9b29cf2d7e19(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: &mut R<4>) -> R<2> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z2; 5];
	let [mut x6, mut x7, mut x3_0] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i5d43f91b8a0c5eca(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: R<2> = lo(x4);
		let t13 = x3_0 + cat_w(t12, Z2);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16 = ceq_r(t14, t15);
		x5 = t11 & t16;
		let t17 = clt_r(x4, x3_12);
		let t18: R<2> = lo(x4);
		let t19 = x3_0 + cat_w(t18, Z2);
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: R<2> = lo(x4);
		let t23 = x3_0 + cat_w(t22, Z2);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t21 | t26;
		let t28 = t17 & t27;
		let t29 = live & t28;
		{
			let t30 = x4;
			x4 = x4 - t29;
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = live & t31;
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z4;
			let t35 = live & x5;
			let t36 = live & !x5;
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40 = clt_r(x4, x3_12);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41: R<2> = lo(x4);
				let t42 = x3_0 + cat_w(t41, Z2);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = t43 - t44;
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: R<2> = lo(x8);
				let t48 = x7 - cat_w(t47, Z2);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[2]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[3]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<2> = R([vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4))]);
				let t52: R<2> = R([vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = t46 | t54;
				let t56 = t39 & t55;
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = live & !t56;
				}
				let t58 = t39 & live;
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<2> = lo(x8);
					let t61 = t59 + cat_w(t60, Z2);
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = t39 & live;
				let t63 = splat(1u32);
				let t64 = x4 + t63;
				let t65 = x4;
				x4 = t64;
				t39 = t39 & live;
			}
			if any(&live) {
				let mut t66 = Z4;
				let t67 = live & x5;
				let t68 = live & !x5;
				{
					let t69 = splat64(0u64) - x6;
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_t_ld`.
pub(super) unsafe fn ic854225e04112459(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1: R<2> = lo(x2);
	let t2 = cat_w(t0, Z2) + cat_w(t1, Z2);
	x4 = i392b7a25dfa273b1(l, lid0, live, x0, t2, x3);
	let t3: R<4>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `clif_bloom_mask`.
pub(super) unsafe fn ic8a967ae038bc584(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<4> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x13: u64 = 0;
	let mut x18: u64 = 0;
	let mut x23: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x3, mut x6, mut x7, mut x11, mut x12, mut x16, mut x17, mut x21, mut x22, mut x26, mut x27] = [Z2; 11];
	let [mut x4, mut x9, mut x10, mut x14, mut x15, mut x19, mut x20, mut x24, mut x25, mut x29, mut x30] = [Z4; 11];
	let mut live = k;
	let mut res = Z4;
	x3 = Z2;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	let t0 = shr64(x4, 0u64 as u32);
	x6 = lo(t0);
	let t1 = splat(63u32);
	x7 = x6 & t1;
	x8 = 1u64;
	let t2 = x7 & t1;
	let t3: R<2> = lo(t2);
	x9 = shlv64(splat64(x8), t3);
	x10 = splat64(x5) | x9;
	let t4 = shr64(x4, 6u64 as u32);
	x11 = lo(t4);
	x12 = x11 & t1;
	x13 = 1u64;
	let t5 = x12 & t1;
	let t6: R<2> = lo(t5);
	x14 = shlv64(splat64(x13), t6);
	x15 = x10 | x14;
	let t7 = shr64(x4, 12u64 as u32);
	x16 = lo(t7);
	x17 = x16 & t1;
	x18 = 1u64;
	let t8 = x17 & t1;
	let t9: R<2> = lo(t8);
	x19 = shlv64(splat64(x18), t9);
	x20 = x15 | x19;
	let t10 = shr64(x4, 18u64 as u32);
	x21 = lo(t10);
	x22 = x21 & t1;
	x23 = 1u64;
	let t11 = x22 & t1;
	let t12: R<2> = lo(t11);
	x24 = shlv64(splat64(x23), t12);
	x25 = x20 | x24;
	let t13 = shr64(x4, 24u64 as u32);
	x26 = lo(t13);
	x27 = x26 & t1;
	x28 = 1u64;
	let t14 = x27 & t1;
	let t15: R<2> = lo(t14);
	x29 = shlv64(splat64(x28), t15);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ic8b6703c8ebe9a0a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn ic8eea3aa1b823a87(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u32 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u64 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u64 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u64 = 0;
	let mut x42: u8 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x51: u64 = 0;
	let mut x52: u8 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u64 = 0;
	let mut x84: u64 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u64 = 0;
	let [mut x9, mut x46, mut x47] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u64;
	x12 = 0u32;
	x13 = 0u64;
	x14 = 0u32;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u32;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr(((x21 & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	x25 = i99da79998611ed9f(l, lid0, splat(u32::MAX), x24);
	x26 = 63u32.wrapping_sub(x25);
	x27 = 1u64;
	x28 = x27.wrapping_shl(((x26 & 63u32) as u64) as u32);
	x29 = x28.wrapping_add(18446744073709551615u64);
	x30 = x29.wrapping_shl(((x21 & 63u32) as u64) as u32);
	x31 = x22.wrapping_sub(x30);
	x32 = x21.wrapping_add(x26);
	x33 = x32.wrapping_add(18446744073709551614u64 as u32);
	x34 = x31.wrapping_shr(((x33 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x26.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x35 = t0;
	x36 = x35.wrapping_add(x34);
	let t1: u32;
	if ((((x33) & (63u32))) < (32u32)) {
		t1 = (x27 as u32).wrapping_shl((x33 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x37 = t1;
	x38 = x37.wrapping_add(18446744073709551615u64 as u32);
	x7 = (x31 as u32) & x38;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x36.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x39 = t2;
	x40 = x4.wrapping_add(x39);
	x8 = (x0.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	x41 = x8 & 1u64;
	x42 = (x41 != 0u64) as u8;
	if ((((x42) as i32)) != (0i32)) {
		x43 = (x8 as u32) & (18446744073709551614u64 as u32);
		x44 = x4.wrapping_add(x43);
		x45 = x7;
		let t3: R<4>;
		let t4 = bits(&live);
		let mut t5 = [0u32; 16];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[8 + j] = (t8 >> 32) as u32;
		}
		t3 = regs4(t5);
		x46 = t3;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
		x10 = ief37e0268e2e6fe0(l, lid0, splat(u32::MAX), x0, x4, x5, x6);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			x12 = (x0.wrapping_add((x10 as u64) as usize) as *const u32).read_unaligned();
			x13 = x12 as u64;
			x14 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = ((x12 as i32) as i64) as u64;
					x54 = x53;
					x16 = x54;
				} else {
					x55 = (x14 as i32) as u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x55.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x56 = t9;
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add((x17 as u64) as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't10: loop {
						if !(1i32 != 0) { break; }
						't11: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64;
								let t12: u32;
								if ((3u32) < (32u32)) {
									t12 = x65.wrapping_shl(3u32 as u32);
								} else {
									t12 = 0u32;
								}
								x66 = t12;
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add((x67.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t13: u32;
								if ((((x69) as i32)) != (0i32)) {
									t13 = x70;
								} else {
									t13 = x18;
								}
								x71 = t13;
								let t14: u32;
								if ((((x69) as i32)) != (0i32)) {
									t14 = x19;
								} else {
									t14 = x64;
								}
								x72 = t14;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't11;
							} else {
								x75 = x18;
								x20 = x75;
								break 't10;
							}
						}
					}
					x76 = x20;
					let t15: u32;
					if ((3u32) < (32u32)) {
						t15 = x76.wrapping_shl(3u32 as u32);
					} else {
						t15 = 0u32;
					}
					x77 = t15;
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add((x78.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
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
			x86 = (x0.wrapping_add((x10 as u64) as usize) as *const u64).read_unaligned();
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = splat64(x88);
	}
	res = x9;
	return res;
}

/// `rr_tape_u32`.
#[inline]
pub(super) unsafe fn ic9055e7edbf5b0da(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn ic915fb6aebd89fd1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = i05d8562f3c727123(l, lid0, live, x0, x1, 3u32);
	x4 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 4u32, x2.wrapping_shr(7u32 as u32));
	let t0 = id24ad362ddeee67f(l, lid0, live, x0, x1, x4, (x2 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32)).wrapping_mul(x3), 8u32);
	let t1 = i994290b359c24673(l, lid0, live, x3);
	res = t0 & t1;
	return res;
}

/// `wv_held_in`.
pub(super) unsafe fn ic930150d6ba5c3a4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3: R<2>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			t3 = i398b978bd722342d(l, lid0, live, x1, x2);
		}
		let t9 = i886022cadc64afd3(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = ifa0fd9df13f4070d(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `tot_a`.
#[inline]
pub(super) unsafe fn ic93a6a85e86a1c42(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(128u32));
	return res;
}

/// `phase_pscan`.
pub(super) unsafe fn ic988f166beb94338(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x6 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	let t0 = Z2;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let t6: R<2>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(4 * r))));
			} else {
				let mut t8 = Z2;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x10 = t4;
		let t13 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 7) < ((x6) as u64) {
			let t15 = cne_r(x10, t0);
			{
				let t16 = x7 + x11_0;
				let t17 = splat(4u32);
				let t18 = t17 * t16;
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20 = t19 + t18;
				let t21 = words2(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22 = x7 + x11_0;
			let t23 = t22 + x10;
			let t24 = splat(1u32);
			let t25 = t23 - t24;
			let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t27 = words2(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29 = clt_r(t1, t28);
			let t30 = live & t29;
			{
				let t31 = cne_r(x10, t0);
				let t32 = t30 & t31;
				{
					let t33 = x7 + x11_0;
					let t34 = splat(4u32);
					let t35 = t34 * t33;
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37 = t36 + t35;
					let t38 = words2(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39 = x7 + x11_0;
				let t40 = t39 + x10;
				let t41 = splat(1u32);
				let t42 = t40 - t41;
				let t43: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t44 = words2(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46 = cne_r(t45, t0);
		let t47 = live & t46;
		{
			live = live & !t47;
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49 = t48 * x7;
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51 = t50 + t49;
			let t52 = splat(x6);
			let t53 = words2(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
			let t55: R<2>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 8];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = i9d514009506246fc(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = regs2(t57);
			let t60 = ia6eaced31a0ae74d(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}

/// `wv_xwalk`.
pub(super) unsafe fn ic9dbc49d92e1cb89(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z2; 27];
	let [mut x19, mut x30] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		res = bsl_r(t9, t6, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = cne_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<2>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = i781c451ddbdf025e(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<2>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = words4(t34);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i3440cf059c1b5924(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<2> = lo(t37);
			let t45 = t32 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t21);
			let t47: R<2>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = words2(x5);
				let t50 = words2(t24);
				let t51 = words2(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i8e04424586032415(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 88);
			let t57: R<2>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let t60 = words2(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ie2683c70c839e9cc(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65 = ceq_r(x7, t7);
			let t66 = t21 & t65;
			if any(&t66) {
				let t67 = cne_r(x8, t7);
				let mut t68 = Z2;
				let t69 = t66 & t67;
				let t70 = t66 & !t67;
				if any(&t69) {
					let t71 = i231cfdd0e43317fb(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = bsl_r(t69, t71, t68);
				}
				{
					t68 = bsl_r(t70, t6, t68);
				}
				res = bsl_r(t66, t68, res);
				live = live & !t66;
			}
			let t72 = t21 & live;
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 88);
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words4(t74);
					let t78 = words2(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = regs2(t79);
				} else {
					t75 = i781c451ddbdf025e(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = ceq_r(t75, t82);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 88);
				let t85: R<2>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = words4(t84);
					let t88 = words2(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = regs2(t89);
				} else {
					t85 = iac98e9ce7091c25a(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92 = ceq_r(x10, t7);
				let t93 = x9 & t92;
				let t94 = t72 & t93;
				{
					res = bsl_r(t94, t6, res);
					live = live & !t94;
				}
				let t95 = t72 & live;
				if any(&t95) {
					let mut t96 = Z2;
					let t97 = t95 & x9;
					let t98 = t95 & !x9;
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 88);
						let t101: R<2>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = words4(t100);
							let t104 = words2(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = regs2(t105);
						} else {
							t101 = icc4964c5f18c2c5d(l, lid0, t97, t100, x10);
						}
						t96 = bsl_r(t97, t101, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 88);
					let t110: R<2>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = words4(t109);
						let t113 = words2(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t117 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = regs2(t114);
					} else {
						t110 = ie2683c70c839e9cc(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 88);
					let t120: R<2>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = words4(t119);
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = regs2(t124);
					} else {
						t120 = i781c451ddbdf025e(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128 = ceq_r(t120, t127);
					let t129 = t95 & t128;
					let mut t130: R<2> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 88);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 88);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 88);
						let t137: R<2>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = words4(t134);
							let t140 = words2(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = regs2(t141);
						} else {
							t137 = i3440cf059c1b5924(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<2> = lo(t137);
						let t145 = t132 + cat_w(t144, Z2);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t146[r]), vreinterpretq_s32_u32(t147[r]))));
						t130 = bsl_r(t129, t148, t130);
					}
					x13 = t130;
					let t149 = i8d94b864fbcaa5d7(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = bits(&t95);
					if t150.count_ones() <= 2 {
						let t151 = words2(x5);
						let t152 = words2(x12);
						let mut t153 = t150;
						while t153 != 0 {
							let j = t153.trailing_zeros() as usize;
							t153 &= t153 - 1;
							let t154: *const u8 = ((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i7bd63c3f12c00107(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t154, t151[j], t152[j]);
						}
					} else {
						let t155 = iota(0u32);
						let t156: R<2> = R(core::array::from_fn(|r| vmulq_u32(t155[r], vdupq_n_u32(200))));
						let t157: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t155[r], vdupq_n_u32(200))));
						let t158 = cat_w(lo(t156), lo(t157));
						let t159 = splat64((t149.as_ptr() as *const u8) as usize as u64) + t158;
						let t160 = cat_w(lo(t159), hi(t159));
						i6b5c6028d9e8cefb(l, lid0, t95, x0b, x0i, t160, x5, x12);
					}
					x15 = ifa0fd9df13f4070d(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t161 = t95;
					loop {
						let t162 = cne_r(x15, t7);
						t161 = t161 & t162;
						if !any(&t161) { break; }
						let mut t163 = Z2;
						let t164 = t161 & x9;
						let mut t165: R<2> = x9;
						if any(&t164) {
							let t166 = cge_r(x15, x11);
							let t167 = t164 & !t166;
							let mut t168: R<2> = t166;
							if any(&t167) {
								let t169 = ix_on(t167, t0);
								let t170 = ld_u64(x0b as *const u8, t169, 88);
								let t171 = ifb4fe82a4a368ba3(l, lid0, t167, t170, x10, x15);
								let t172 = !t171;
								t168 = bsl_r(t167, t172, t168);
							}
							t165 = bsl_r(t164, t168, t165);
						}
						let t173 = t161 & t165;
						if any(&t173) {
							t163 = t163 | t173;
						}
						let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t163[r])));
						if any(&t174) {
							let t175 = i0a13e48875a440f5(l, lid0, t174, x0b, x0i, x1, x5, x7, x15);
							let t176 = !t175;
							let t177 = t174 & t176;
							if any(&t177) {
								t163 = t163 | t177;
							}
							let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t174[r], live[r]), t163[r])));
							if any(&t178) {
								let t179 = cne_r(x12, t7);
								let t180 = t178 & t179;
								let mut t181: R<2> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t0);
									let t183 = ld_u64(x0b as *const u8, t182, 88);
									let t184 = ix_on(t180, t0);
									let t185 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t184, 88);
									let t186 = i8cc22d63acad04d5(l, lid0, t180, t183, t185, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t187 = !t186;
									t181 = bsl_r(t180, t187, t181);
								}
								let t188 = t178 & t181;
								if any(&t188) {
									t163 = t163 | t188;
								}
								let t189: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t163[r])));
								if any(&t189) {
									let t190: R<2>;
									let t191 = bits(&t189);
									if t191.count_ones() <= 2 {
										let t192 = words2(x1);
										let t193 = words2(x15);
										let t194 = words4(x3);
										let t195 = words2(x4);
										let t196 = words2(x6);
										let mut t197 = [0u32; 8];
										let mut t198 = t191;
										while t198 != 0 {
											let j = t198.trailing_zeros() as usize;
											t198 &= t198 - 1;
											let t199 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t192[j], t193[j], 1i32, ((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8, t195[j], t196[j]);
											t197[j] = t199;
										}
										t190 = regs2(t197);
									} else {
										let t200 = splat(1i32 as u32);
										t190 = i95be87d7b8a83887(l, lid0, t189, x0b, x0i, x1, x15, t200, x3, x4, x6);
									}
									x6 = bsl_r(t189, t190, x6);
									if x2 {
										res = bsl_r(t189, x6, res);
										live = live & !t189;
									}
								}
							}
						}
						let t201 = t161 & live;
						let t202 = ifa0fd9df13f4070d(l, lid0, t201, t149.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t201, t202, x15);
						t161 = t161 & live;
					}
					let t203 = t95 & live;
					if any(&t203) {
						let t204 = cne_r(x12, t7);
						let mut t205 = Z2;
						let t206 = t203 & t204;
						let t207 = t203 & !t204;
						if any(&t206) {
							let t208 = i231cfdd0e43317fb(l, lid0, t206, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t205 = bsl_r(t206, t208, t205);
						}
						{
							t205 = bsl_r(t207, x6, t205);
						}
						res = bsl_r(t203, t205, res);
						live = live & !t203;
					}
				}
			}
		}
		if any(&live) {
			let t209 = ix_on(live, t0);
			let t210 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t209, 88);
			let t211: R<2>;
			let t212 = bits(&live);
			if t212.count_ones() <= 2 {
				let t213 = words4(t210);
				let t214 = words2(x5);
				let mut t215 = [0u32; 8];
				let mut t216 = t212;
				while t216 != 0 {
					let j = t216.trailing_zeros() as usize;
					t216 &= t216 - 1;
					let t217: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t218 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t213[8 + j] as u64) << 32 | t213[j] as u64) as usize as *const u8, t217, t214[j]);
					t215[j] = t218;
				}
				t211 = regs2(t215);
			} else {
				t211 = iefb6063232ccadc4(l, lid0, live, t210, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t211;
			let t219 = cne_r(x16, t7);
			let t220 = live & t219;
			if any(&t220) {
				let t221: R<2>;
				let t222 = bits(&t220);
				if t222.count_ones() <= 2 {
					let t223 = words2(x16);
					let mut t224 = [0u32; 8];
					let mut t225 = t222;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t227 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t226, t223[j]);
						t224[j] = t227;
					}
					t221 = regs2(t224);
				} else {
					t221 = id2bda353cec2ecde(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t221;
				let t228: R<2>;
				let t229 = bits(&t220);
				if t229.count_ones() <= 2 {
					let t230 = words2(x16);
					let mut t231 = [0u32; 8];
					let mut t232 = t229;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t234 = i630fa43a8988e92a(l, lid0, splat(u32::MAX), t233, t230[j]);
						t231[j] = t234;
					}
					t228 = regs2(t231);
				} else {
					t228 = id2acff592ca82b37(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t228;
				let t235 = cge_r(x17, x18);
				let t236 = t220 & t235;
				{
					res = bsl_r(t236, t6, res);
					live = live & !t236;
				}
				let t237 = t220 & live;
				if any(&t237) {
					let t238 = ix_on(t237, t0);
					let t239 = ld_u64(x0b as *const u8, t238, 88);
					let t240: R<4>;
					let t241 = bits(&t237);
					if t241.count_ones() <= 2 {
						let t242 = words4(t239);
						let t243 = words2(x16);
						let mut t244 = [0u32; 16];
						let mut t245 = t241;
						while t245 != 0 {
							let j = t245.trailing_zeros() as usize;
							t245 &= t245 - 1;
							let t246: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t247 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t242[8 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, t246, t243[j]);
							let t248: u64 = t247 as usize as u64;
							t244[j] = t248 as u32;
							t244[8 + j] = (t248 >> 32) as u32;
						}
						t240 = regs4(t244);
					} else {
						t240 = ie66122626463e28e(l, lid0, t237, t239, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t240;
					let t249 = addrs_w(x19, t237);
					x20 = x17;
					let mut t250 = t237;
					loop {
						let t251 = clt_r(x20, x18);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let mut t252 = Z2;
						let t253 = ix_on(t250, t0);
						let t254 = ld_u64(x0b as *const u8, t253, 88);
						let t255: R<4>;
						let t256 = bits(&t250);
						if t256.count_ones() <= 2 {
							let t257 = words4(t254);
							let mut t258 = [0u32; 16];
							let mut t259 = t256;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8);
								let t261: u64 = t260 as usize as u64;
								t258[j] = t261 as u32;
								t258[8 + j] = (t261 >> 32) as u32;
							}
							t255 = regs4(t258);
						} else {
							t255 = i2f5f39f1efc582e8(l, lid0, t250, t254);
						}
						i9495b31cd8f4dbb3(l, lid0, t250, t255, 1u32);
						let t262 = ib5c82242486cf355(l, lid0, t250, x0b, x0i, x1, x19, x20);
						let t263 = !t262;
						let t264 = t250 & t263;
						if any(&t264) {
							t252 = t252 | t264;
						}
						let t265: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t250[r], live[r]), t252[r])));
						if any(&t265) {
							let t266: R<2>;
							let t267 = bits(&t265);
							if t267.count_ones() <= 2 {
								let t268 = words4(x19);
								let t269 = words2(x20);
								let mut t270 = [0u32; 8];
								let mut t271 = t267;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j]);
									t270[j] = t272 as u32;
								}
								t266 = regs2(t270);
							} else {
								t266 = i3a9a1e2bf6fa96be(l, lid0, t265, x19, x20);
							}
							let t273: R<2>;
							let t274 = bits(&t265);
							if t274.count_ones() <= 2 {
								let t275 = words2(x1);
								let t276 = words2(x20);
								let t277 = words2(t266);
								let t278 = words4(x3);
								let t279 = words2(x4);
								let t280 = words2(x6);
								let mut t281 = [0u32; 8];
								let mut t282 = t274;
								while t282 != 0 {
									let j = t282.trailing_zeros() as usize;
									t282 &= t282 - 1;
									let t283 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t275[j], t276[j], t277[j] as i32, ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], t280[j]);
									t281[j] = t283;
								}
								t273 = regs2(t281);
							} else {
								t273 = i95be87d7b8a83887(l, lid0, t265, x0b, x0i, x1, x20, t266, x3, x4, x6);
							}
							x6 = bsl_r(t265, t273, x6);
							if x2 {
								res = bsl_r(t265, x6, res);
								live = live & !t265;
							}
						}
						let t284 = t250 & live;
						let t285 = x20;
						x20 = x20 - t284;
						t250 = t250 & live;
					}
					let t286 = t237 & live;
					if any(&t286) {
						res = bsl_r(t286, x6, res);
						live = live & !t286;
					}
				}
			}
			if any(&live) {
				let t287: R<2>;
				let t288 = bits(&live);
				if t288.count_ones() <= 2 {
					let mut t289 = [0u32; 8];
					let mut t290 = t288;
					while t290 != 0 {
						let j = t290.trailing_zeros() as usize;
						t290 &= t290 - 1;
						let t291: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t292 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t291);
						t289[j] = if t292 { u32::MAX } else { 0 };
					}
					t287 = regs2(t289);
				} else {
					t287 = i794d36bde36f8a6e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t293 = !t287;
				let t294 = live & t293;
				{
					res = bsl_r(t294, t6, res);
					live = live & !t294;
				}
				if any(&live) {
					let t295 = ix_on(live, t0);
					let t296 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t295, 88);
					let t297: R<2>;
					let t298 = bits(&live);
					if t298.count_ones() <= 2 {
						let t299 = words4(t296);
						let t300 = words2(x5);
						let mut t301 = [0u32; 8];
						let mut t302 = t298;
						while t302 != 0 {
							let j = t302.trailing_zeros() as usize;
							t302 &= t302 - 1;
							let t303 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, t300[j], 2u32);
							t301[j] = t303;
						}
						t297 = regs2(t301);
					} else {
						t297 = iac98e9ce7091c25a(l, lid0, live, t296, x5, 2u32);
					}
					x21 = bsl_r(live, t297, x21);
					let t304 = ix_on(live, t0);
					let t305 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t304, 88);
					let t306: R<2>;
					let t307 = bits(&live);
					if t307.count_ones() <= 2 {
						let t308 = words4(t305);
						let t309 = words2(x5);
						let mut t310 = [0u32; 8];
						let mut t311 = t307;
						while t311 != 0 {
							let j = t311.trailing_zeros() as usize;
							t311 &= t311 - 1;
							let t312 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t308[8 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8, t309[j], 3u32);
							t310[j] = t312;
						}
						t306 = regs2(t310);
					} else {
						t306 = iac98e9ce7091c25a(l, lid0, live, t305, x5, 3u32);
					}
					x22 = t306;
					let t313 = ix_on(live, t0);
					let t314 = ld_u64(x0b as *const u8, t313, 88);
					let t315: R<2>;
					let t316 = bits(&live);
					if t316.count_ones() <= 2 {
						let t317 = words4(t314);
						let t318 = words2(x21);
						let mut t319 = [0u32; 8];
						let mut t320 = t316;
						while t320 != 0 {
							let j = t320.trailing_zeros() as usize;
							t320 &= t320 - 1;
							let t321 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t317[8 + j] as u64) << 32 | t317[j] as u64) as usize as *const u8, t318[j]);
							t319[j] = vgetq_lane_u32::<0>(t321[0]);
						}
						t315 = regs2(t319);
					} else {
						t315 = icc4964c5f18c2c5d(l, lid0, live, t314, x21);
					}
					x23 = t315;
					let t322 = ix_on(live, t0);
					let t323 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t322, 88);
					let t324: R<2>;
					let t325 = bits(&live);
					if t325.count_ones() <= 2 {
						let t326 = words4(t323);
						let t327 = words2(x1);
						let mut t328 = [0u32; 8];
						let mut t329 = t325;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, t327[j]);
							t328[j] = if t330 { u32::MAX } else { 0 };
						}
						t324 = regs2(t328);
					} else {
						t324 = i263e13c2604cb973(l, lid0, live, t323, x1);
					}
					let mut t331 = Z2;
					let t332 = live & t324;
					let t333 = live & !t324;
					{
						let t334 = splat((-1i32) as u32);
						t331 = bsl_r(t332, t334, t331);
					}
					{
						let t335 = splat(1i32 as u32);
						t331 = bsl_r(t333, t335, t331);
					}
					x24 = t331;
					let t336: R<2>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let mut t338 = [0u32; 8];
						let mut t339 = t337;
						while t339 != 0 {
							let j = t339.trailing_zeros() as usize;
							t339 &= t339 - 1;
							let t340 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t338[j] = vgetq_lane_u32::<0>(t340[0]);
						}
						t336 = regs2(t338);
					} else {
						t336 = i48b4841372ac79e4(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t336, x25);
					let t341: R<2>;
					let t342 = bits(&live);
					if t342.count_ones() <= 2 {
						let t343 = words2(x24);
						let t344 = words2(x25);
						let mut t345 = [0u32; 8];
						let mut t346 = t342;
						while t346 != 0 {
							let j = t346.trailing_zeros() as usize;
							t346 &= t346 - 1;
							let t347: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t348 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t347, t343[j] as i32, t344[j] != 0);
							t345[j] = if t348 { u32::MAX } else { 0 };
						}
						t341 = regs2(t345);
					} else {
						t341 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t341;
					let t349: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t350: R<2>;
					let t351 = bits(&live);
					if t351.count_ones() <= 2 {
						let t352 = words2(t349);
						let t353 = words2(x25);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t357 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t356, t352[j] as i32, t353[j] != 0);
							t354[j] = if t357 { u32::MAX } else { 0 };
						}
						t350 = regs2(t354);
					} else {
						t350 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t349, x25);
					}
					x27 = t350;
					let t358 = ceq_r(x22, t7);
					let t359 = live & t358;
					if any(&t359) {
						let t360 = ceq_r(x21, t7);
						let t361 = !x27;
						let t362 = t360 | t361;
						let t363 = t359 & t362;
						{
							res = bsl_r(t363, t6, res);
							live = live & !t363;
						}
						let t364 = t359 & live;
						if any(&t364) {
							let t365 = ix_on(t364, t0);
							let t366 = ld_u64(x0b as *const u8, t365, 88);
							let t367 = i861fa077bfc2d100(l, lid0, t364, t366, x21);
							x29 = ifa0fd9df13f4070d(l, lid0, t364, t367.as_ptr() as *const u8, 0u32);
							let mut t368 = t364;
							loop {
								let t369 = cne_r(x29, t7);
								t368 = t368 & t369;
								if !any(&t368) { break; }
								let mut t370 = Z2;
								let t371 = i0a13e48875a440f5(l, lid0, t368, x0b, x0i, x1, x5, x21, x29);
								let t372 = !t371;
								let t373 = t368 & !t372;
								let mut t374: R<2> = t372;
								if any(&t373) {
									let t375 = i53b0e286e11e0306(l, lid0, t373, x0b, x0i, x1, x5, x29, -1i32);
									let t376 = !t375;
									t374 = bsl_r(t373, t376, t374);
								}
								let t377 = t368 & t374;
								if any(&t377) {
									t370 = t370 | t377;
								}
								let t378: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t370[r])));
								if any(&t378) {
									let t379: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t380: R<2>;
									let t381 = bits(&t378);
									if t381.count_ones() <= 2 {
										let t382 = words2(x1);
										let t383 = words2(x29);
										let t384 = words2(t379);
										let t385 = words4(x3);
										let t386 = words2(x4);
										let t387 = words2(x6);
										let mut t388 = [0u32; 8];
										let mut t389 = t381;
										while t389 != 0 {
											let j = t389.trailing_zeros() as usize;
											t389 &= t389 - 1;
											let t390 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t382[j], t383[j], t384[j] as i32, ((t385[8 + j] as u64) << 32 | t385[j] as u64) as usize as *const u8, t386[j], t387[j]);
											t388[j] = t390;
										}
										t380 = regs2(t388);
									} else {
										t380 = i95be87d7b8a83887(l, lid0, t378, x0b, x0i, x1, x29, t379, x3, x4, x6);
									}
									x6 = bsl_r(t378, t380, x6);
									if x2 {
										res = bsl_r(t378, x6, res);
										live = live & !t378;
									}
								}
								let t391 = t368 & live;
								let t392 = ifa0fd9df13f4070d(l, lid0, t391, t367.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t391, t392, x29);
								t368 = t368 & live;
							}
							let t393 = t364 & live;
							if any(&t393) {
								res = bsl_r(t393, x6, res);
								live = live & !t393;
							}
						}
					}
					if any(&live) {
						let t394 = ix_on(live, t0);
						let t395 = ld_u64(x0b as *const u8, t394, 88);
						let t396: R<4>;
						let t397 = bits(&live);
						if t397.count_ones() <= 2 {
							let t398 = words4(t395);
							let mut t399 = [0u32; 16];
							let mut t400 = t397;
							while t400 != 0 {
								let j = t400.trailing_zeros() as usize;
								t400 &= t400 - 1;
								let t401 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t398[8 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8);
								let t402: u64 = t401 as usize as u64;
								t399[j] = t402 as u32;
								t399[8 + j] = (t402 >> 32) as u32;
							}
							t396 = regs4(t399);
						} else {
							t396 = i2f5f39f1efc582e8(l, lid0, live, t395);
						}
						x30 = t396;
						let t403 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t404 = Z2;
						let t405 = live & x26;
						let t406 = live & !x26;
						if any(&t405) {
							let t407 = ix_on(t405, t0);
							let t408 = ld_u64(x0b as *const u8, t407, 88);
							let t409: R<2>;
							let t410 = bits(&t405);
							if t410.count_ones() <= 2 {
								let t411 = words4(t408);
								let t412 = words2(x22);
								let mut t413 = [0u32; 8];
								let mut t414 = t410;
								while t414 != 0 {
									let j = t414.trailing_zeros() as usize;
									t414 &= t414 - 1;
									let t415 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j]);
									t413[j] = vgetq_lane_u32::<0>(t415[0]);
								}
								t409 = regs2(t413);
							} else {
								t409 = icc4964c5f18c2c5d(l, lid0, t405, t408, x22);
							}
							t404 = bsl_r(t405, t409, t404);
						}
						{
							t404 = bsl_r(t406, x23, t404);
						}
						x32 = bsl_r(live, t404, x32);
						let mut t416 = live;
						loop {
							let t417 = clt_r(x31, x32);
							t416 = t416 & t417;
							if !any(&t416) { break; }
							let mut t418 = Z2;
							i9495b31cd8f4dbb3(l, lid0, t416, x30, 1u32);
							let t419 = ix_on(t416, t0);
							let t420 = ld_u64(x0b as *const u8, t419, 88);
							let t421 = ifb4fe82a4a368ba3(l, lid0, t416, t420, x22, x31);
							let t422 = !t421;
							let t423 = t416 & !t422;
							let mut t424: R<2> = t422;
							if any(&t423) {
								let t425 = i0a13e48875a440f5(l, lid0, t423, x0b, x0i, x1, x5, x22, x31);
								let t426 = !t425;
								t424 = bsl_r(t423, t426, t424);
							}
							let t427 = t416 & !t424;
							let mut t428: R<2> = t424;
							if any(&t427) {
								let t429 = i53b0e286e11e0306(l, lid0, t427, x0b, x0i, x1, x5, x31, 1i32);
								let t430 = !t429;
								t428 = bsl_r(t427, t430, t428);
							}
							let t431 = t416 & t428;
							if any(&t431) {
								t418 = t418 | t431;
							}
							let t432: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t416[r], live[r]), t418[r])));
							if any(&t432) {
								let t433: R<2>;
								let t434 = bits(&t432);
								if t434.count_ones() <= 2 {
									let t435 = words2(x1);
									let t436 = words2(x31);
									let t437 = words2(x24);
									let t438 = words4(x3);
									let t439 = words2(x4);
									let t440 = words2(x6);
									let mut t441 = [0u32; 8];
									let mut t442 = t434;
									while t442 != 0 {
										let j = t442.trailing_zeros() as usize;
										t442 &= t442 - 1;
										let t443 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t435[j], t436[j], t437[j] as i32, ((t438[8 + j] as u64) << 32 | t438[j] as u64) as usize as *const u8, t439[j], t440[j]);
										t441[j] = t443;
									}
									t433 = regs2(t441);
								} else {
									t433 = i95be87d7b8a83887(l, lid0, t432, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t432, t433, x6);
								if x2 {
									res = bsl_r(t432, x6, res);
									live = live & !t432;
								}
							}
							let t444 = t416 & live;
							let t445 = x31;
							x31 = x31 - t444;
							t416 = t416 & live;
						}
						if any(&live) {
							let t446 = ceq_r(x21, t7);
							let t447 = !x27;
							let t448 = t446 | t447;
							let t449 = live & t448;
							{
								res = bsl_r(t449, x6, res);
								live = live & !t449;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t450 = live;
								loop {
									let t451 = cne_r(x33, t7);
									let t452 = cne_r(x33, x21);
									let t453 = t451 & t452;
									t450 = t450 & t453;
									if !any(&t450) { break; }
									let t454 = ix_on(t450, t0);
									let t455 = ld_u64(x0b as *const u8, t454, 88);
									let t456 = ief9a5e5d927dcf60(l, lid0, t450, t455, x33);
									let t457 = iota(0u32);
									let t458 = ix_on(t450, t457);
									let t459 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t458, 80);
									x33 = bsl_r(t450, t459, x33);
								}
								let t460 = ceq_r(x33, x21);
								let t461 = live & t460;
								if any(&t461) {
									x33 = x22;
									let mut t462 = t461;
									loop {
										let t463 = cne_r(x33, x21);
										t462 = t462 & t463;
										if !any(&t462) { break; }
										let mut t464 = Z2;
										let t465 = ix_on(t462, t0);
										let t466 = ld_u64(x0b as *const u8, t465, 88);
										let t467 = ief9a5e5d927dcf60(l, lid0, t462, t466, x33);
										x35 = 0u32;
										let t468: R<2>;
										let t469 = bits(&t462);
										if t469.count_ones() <= 2 {
											let mut t470 = [0u32; 8];
											let mut t471 = t469;
											while t471 != 0 {
												let j = t471.trailing_zeros() as usize;
												t471 &= t471 - 1;
												let t472: *const u8 = ((t467.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t473 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t472);
												t470[j] = t473;
											}
											t468 = regs2(t470);
										} else {
											t468 = i3236d08c000a06c2(l, lid0, t462, t467.as_ptr() as *const u8, 0u32);
										}
										x36 = t468;
										let mut t474 = t462;
										loop {
											let t475 = splat(x35);
											let t476 = clt_r(t475, x36);
											t474 = t474 & t476;
											if !any(&t474) { break; }
											let mut t477 = Z2;
											i9495b31cd8f4dbb3(l, lid0, t474, x30, 1u32);
											let t478 = ix_on(t474, t0);
											let t479 = ld_u64(x0b as *const u8, t478, 88);
											let t480 = splat(x35);
											x37 = ibb0a0e044c8ebce0(l, lid0, t474, t479, t467.as_ptr() as *const u8, 0u32, t480);
											let t481 = ceq_r(x37, t7);
											let t482 = cge_r(x37, x23);
											let t483 = t481 | t482;
											let t484 = t474 & !t483;
											let mut t485: R<2> = t483;
											if any(&t484) {
												let t486 = ix_on(t484, t0);
												let t487 = ld_u64(x0b as *const u8, t486, 88);
												let t488 = iota(0u32);
												let t489 = ix_on(t484, t488);
												let t490 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
												let t491 = ifb4fe82a4a368ba3(l, lid0, t484, t487, t490, x37);
												let t492 = !t491;
												t485 = bsl_r(t484, t492, t485);
											}
											let t493 = t474 & !t485;
											let mut t494: R<2> = t485;
											if any(&t493) {
												let t495 = i0a13e48875a440f5(l, lid0, t493, x0b, x0i, x1, x5, x21, x37);
												let t496 = !t495;
												t494 = bsl_r(t493, t496, t494);
											}
											let t497 = t474 & !t494;
											let mut t498: R<2> = t494;
											if any(&t497) {
												let t499 = i53b0e286e11e0306(l, lid0, t497, x0b, x0i, x1, x5, x37, -1i32);
												let t500 = !t499;
												t498 = bsl_r(t497, t500, t498);
											}
											let t501 = t474 & t498;
											if any(&t501) {
												t477 = t477 | t501;
											}
											let t502: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t474[r], live[r]), t477[r])));
											if any(&t502) {
												let t503: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t504: R<2>;
												let t505 = bits(&t502);
												if t505.count_ones() <= 2 {
													let t506 = words2(x1);
													let t507 = words2(x37);
													let t508 = words2(t503);
													let t509 = words4(x3);
													let t510 = words2(x4);
													let t511 = words2(x6);
													let mut t512 = [0u32; 8];
													let mut t513 = t505;
													while t513 != 0 {
														let j = t513.trailing_zeros() as usize;
														t513 &= t513 - 1;
														let t514 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t506[j], t507[j], t508[j] as i32, ((t509[8 + j] as u64) << 32 | t509[j] as u64) as usize as *const u8, t510[j], t511[j]);
														t512[j] = t514;
													}
													t504 = regs2(t512);
												} else {
													t504 = i95be87d7b8a83887(l, lid0, t502, x0b, x0i, x1, x37, t503, x3, x4, x6);
												}
												x6 = bsl_r(t502, t504, x6);
												if x2 {
													res = bsl_r(t502, x6, res);
													live = live & !t502;
												}
											}
											let t515 = t474 & live;
											let t516 = x35;
											x35 = x35.wrapping_add(1u32);
											t474 = t474 & live;
										}
										let t517: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t462[r], live[r]), t464[r])));
										if any(&t517) {
											let t518 = iota(0u32);
											let t519 = ix_on(t517, t518);
											let t520 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t519, 80);
											x33 = bsl_r(t517, t520, x33);
										}
										let t521 = t462 & live;
										t462 = t462 & live;
									}
									let t522 = t461 & live;
									if any(&t522) {
										res = bsl_r(t522, x6, res);
										live = live & !t522;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t523 = live;
									loop {
										let t524 = splat(x38);
										let t525 = clt_r(t524, x23);
										t523 = t523 & t525;
										if !any(&t523) { break; }
										let mut t526 = Z2;
										i9495b31cd8f4dbb3(l, lid0, t523, x30, 1u32);
										let t527 = ix_on(t523, t0);
										let t528 = ld_u64(x0b as *const u8, t527, 88);
										let t529 = splat(x38);
										let t530 = ifb4fe82a4a368ba3(l, lid0, t523, t528, x21, t529);
										let t531 = !t530;
										let t532 = t523 & !t531;
										let mut t533: R<2> = t531;
										if any(&t532) {
											let t534 = ix_on(t532, t0);
											let t535 = ld_u64(x0b as *const u8, t534, 88);
											let t536 = splat(x38);
											let t537 = ifb4fe82a4a368ba3(l, lid0, t532, t535, x22, t536);
											t533 = bsl_r(t532, t537, t533);
										}
										let t538 = t523 & !t533;
										let mut t539: R<2> = t533;
										if any(&t538) {
											let t540 = splat(x38);
											let t541 = i0a13e48875a440f5(l, lid0, t538, x0b, x0i, x1, x5, x21, t540);
											let t542 = !t541;
											t539 = bsl_r(t538, t542, t539);
										}
										let t543 = t523 & !t539;
										let mut t544: R<2> = t539;
										if any(&t543) {
											let t545 = splat(x38);
											let t546 = i53b0e286e11e0306(l, lid0, t543, x0b, x0i, x1, x5, t545, -1i32);
											let t547 = !t546;
											t544 = bsl_r(t543, t547, t544);
										}
										let t548 = t523 & t544;
										if any(&t548) {
											t526 = t526 | t548;
										}
										let t549: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t523[r], live[r]), t526[r])));
										if any(&t549) {
											let t550: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t551: R<2>;
											let t552 = bits(&t549);
											if t552.count_ones() <= 2 {
												let t553 = words2(x1);
												let t554 = words2(t550);
												let t555 = words4(x3);
												let t556 = words2(x4);
												let t557 = words2(x6);
												let mut t558 = [0u32; 8];
												let mut t559 = t552;
												while t559 != 0 {
													let j = t559.trailing_zeros() as usize;
													t559 &= t559 - 1;
													let t560 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t553[j], x38, t554[j] as i32, ((t555[8 + j] as u64) << 32 | t555[j] as u64) as usize as *const u8, t556[j], t557[j]);
													t558[j] = t560;
												}
												t551 = regs2(t558);
											} else {
												let t561 = splat(x38);
												t551 = i95be87d7b8a83887(l, lid0, t549, x0b, x0i, x1, t561, t550, x3, x4, x6);
											}
											x6 = bsl_r(t549, t551, x6);
											if x2 {
												res = bsl_r(t549, x6, res);
												live = live & !t549;
											}
										}
										let t562 = t523 & live;
										let t563 = x38;
										x38 = x38.wrapping_add(1u32);
										t523 = t523 & live;
									}
									if any(&live) {
										res = bsl_r(live, x6, res);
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

/// `wv_wave`.
#[inline]
pub(super) unsafe fn ic9e63fa5ddec24e2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i62155d9512bf46fa(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn ica222af4a3011d51(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if ((x2) == (0u32)) {
		res = splat64(4294967295u64);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = i6ece1af9d7a50d59(l, lid0, live, x0, x1, x3);
	let t0 = splat(1u32);
	let t1 = lo(x4) & t0;
	let t2 = eq64(cat_w(t1, Z2), splat64(0u64));
	let t3 = live & t2;
	{
		let t4 = splat64(x3 as u64);
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = shr64(x4, 2u64 as u32);
		x5 = lo(t5);
		let t6 = x5 - t0;
		let t7 = splat(x2);
		let t8 = cge_r(t6, t7);
		let t9 = live & t8;
		{
			let t10 = splat64(4294967295u64);
			res = bsl_w(t9, t10, res);
			live = live & !t9;
		}
		if any(&live) {
			let t11 = splat(x2);
			x6 = t11 - x5;
			let t12 = splat(2u32);
			let t13 = lo(x4) & t12;
			let t14 = ne64(cat_w(t13, Z2), splat64(0u64));
			let t15 = live & t14;
			{
				let t16 = cat_w(lo(x6), Z2);
				res = bsl_w(t15, t16, res);
				live = live & !t15;
			}
			if any(&live) {
				let t17 = Z2;
				let t18 = ceq_r(x6, t17);
				let t19 = live & t18;
				{
					let t20 = splat64(4294967295u64);
					res = bsl_w(t19, t20, res);
					live = live & !t19;
				}
				if any(&live) {
					let t21: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t22 = splat(t21 as u32);
					let t23 = splat((t21 >> 32) as u32);
					let t24 = t22 | x6;
					let t25 = cat_w(t24, lo(t23));
					res = bsl_w(live, t25, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `probe_may`.
pub(super) unsafe fn ica391756c013cc73(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: bool = false;
	let mut x10: u32 = 0;
	let mut x11: i64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	x3 = x2.wrapping_add(432usize);
	x4 = 0u32;
	x5 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		't1: {
			x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
			x7 = (x3.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x2.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *const u64).read_unaligned();
			let mut t2: bool = ((x3.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned() & 16u32) != 0u32;
			if t2 {
				t2 = x7 == (x0.wrapping_add(136usize) as *const u32).read_unaligned();
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x8 != 0u64;
			}
			x9 = t3;
			x10 = 0u32;
			loop {
				let mut t4: bool = x10 < x7;
				if t4 {
					t4 = x9;
				}
				if !t4 { break; }
				let t5 = i4d6c91b83dbac2f6(l, lid0, live, x0, x10);
				x9 = ((x3.wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32) == t5;
				let t6 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			if !(x9) {
				break 't1;
			}
			x11 = ic0ae91276da04f33(l, lid0, live, x0, 0u32);
			if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) > (1u32)) {
				x12 = 2611923443488327891u64;
				x13 = 0u32;
				loop {
					if !(x13 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
					let t7 = ic0ae91276da04f33(l, lid0, live, x0, x13);
					x12 = i643aab572f1ef094(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x12, t7 as u64);
					let t8 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t9 = i643aab572f1ef094(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x12, 24301u64);
				x11 = t9 as i64;
			}
			let t10 = i8e2182a05471c889(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x11 as u64);
			let t11 = idd8e6923d9c78178(l, lid0, live, x2, x8 as u32, t10);
			if ((t11) == (0u32)) {
				res = 0i32 != 0;
				return res;
			}
		}
		let t12 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn ica40f2af5d38ade3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = t0 & t1;
	return res;
}

