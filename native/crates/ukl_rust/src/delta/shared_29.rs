//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_measure`.
pub(super) unsafe fn i9c9369ff30141ea2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let [mut x3, mut x6, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z2; 14];
	let [mut x4, mut x5, mut x13, mut x14] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(16u32).wrapping_add(2592u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
	let t0 = Z2;
	let t1 = words2(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3 = x3 + t2;
	let t4 = words2(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6 = x3 + t5;
	let t7 = words2(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9 = x3 + t8;
	let t10 = words2(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = iota(x2);
	let t12 = i0783555482ba722f(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14 = ceq_r(t12, t13);
	let t15 = live & t14;
	{
		live = live & !t15;
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = i6fd4fd02b9903dc0(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = i6fd4fd02b9903dc0(l, lid0, live, t16, t17, t11, t18);
		x6 = ifaaddb657c01ec76(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		x10 = t0;
		x11 = t0;
		x12 = t0;
		let t19 = splat64(0i64 as u64);
		x13 = t19;
		x14 = t19;
		x15 = i0394297a2d3236d8(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21 = cne_r(x15, t13);
			t20 = t20 & t21;
			if !any(&t20) { break; }
			let mut t22 = Z2;
			x13 = i1402d12c24b15e5d(l, lid0, t20, x0, x15);
			x14 = ic73746ec1e691f71(l, lid0, t20, x0, x15);
			x7 = 0i32 != 0;
			x16 = i0fef4c6c6236848c(l, lid0, t20, x0, x4, x5, x13, x14);
			let t23 = x8;
			x8 = x8 - t20;
			let t24 = splat(16u32);
			let t25 = cgt_r(x16, t24);
			let t26 = ceq_r(x11, t0);
			let t27 = t25 & t26;
			let t28 = t20 & t27;
			{
				let t29 = splat(2u32);
				x11 = bsl_r(t28, t29, x11);
			}
			let t30 = splat(a2);
			let t31 = i6fd4fd02b9903dc0(l, lid0, t20, t16, t30, x15, t2);
			let t32: R<4>;
			let t33 = bits(&t20);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
					let t37: u64 = t36 as u64;
					t34[j] = t37 as u32;
					t34[8 + j] = (t37 >> 32) as u32;
				}
				t32 = regs4(t34);
			} else {
				let t38 = i2d811dd0d40d6ed8(l, lid0, t20, x1, 27u32);
				t32 = splat64(t38 as u64);
			}
			let t39 = eq64(t31, t32);
			let t40 = t20 & t39;
			if any(&t40) {
				let t41 = splat(5u32);
				let t42 = i6fd4fd02b9903dc0(l, lid0, t40, t16, t30, x15, t41);
				let t43 = ceq_r(x16, t0);
				let mut t44 = Z2;
				let t45 = t40 & t43;
				let t46 = t40 & !t43;
				{
					t44 = bsl_r(t45, t0, t44);
				}
				{
					let t47 = x16 - t18;
					t44 = bsl_r(t46, t47, t44);
				}
				let t48: R<2>;
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = words4(t42);
					let t51 = words2(t44);
					let mut t52 = [0u32; 8];
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i92611b1ec76e9bd8(l, lid0, splat(u32::MAX), x1, ((t50[8 + j] as u64) << 32 | t50[j] as u64) as i64, t51[j]);
						t52[j] = t54;
					}
					t48 = regs2(t52);
				} else {
					let t55 = splat64(x1 as usize as u64);
					t48 = if72a98c97f8e5843(l, lid0, t40, t55, t42, t44);
				}
				x17 = t48;
				let t56 = cne_r(x17, t13);
				let t57 = t40 & t56;
				{
					let t58: R<2>;
					let t59 = bits(&t57);
					if t59.count_ones() <= 2 {
						let t60 = words2(x17);
						let mut t61 = [0u32; 8];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = ia5f566a0833f9ada(l, lid0, splat(u32::MAX), x1, t60[j]);
							t61[j] = t63;
						}
						t58 = regs2(t61);
					} else {
						t58 = i9b4e1d229617ba1d(l, lid0, t57, x1, x17);
					}
					x18 = t58;
					let t64 = cgt_r(x18, x16);
					let mut t65 = Z2;
					let t66 = t57 & t64;
					let t67 = t57 & !t64;
					{
						t65 = bsl_r(t66, x18, t65);
					}
					{
						t65 = bsl_r(t67, x16, t65);
					}
					let t68 = x9 + t65;
					x9 = bsl_r(t57, t68, x9);
				}
				let t69 = t40 & !t56;
				{
					let t70 = ceq_r(x11, t0);
					let t71 = t69 & t70;
					{
						let t72 = splat(10u32);
						x11 = bsl_r(t71, t72, x11);
					}
				}
				t22 = t22 | t40;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t22[r])));
			if any(&t73) {
				let t74 = x9 + x16;
				x9 = bsl_r(t73, t74, x9);
				let t75 = i6fd4fd02b9903dc0(l, lid0, t73, t16, t30, x15, t2);
				let t76: R<4>;
				let t77 = bits(&t73);
				if t77.count_ones() <= 2 {
					let mut t78 = [0u32; 16];
					let mut t79 = t77;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
						let t81: u64 = t80 as u64;
						t78[j] = t81 as u32;
						t78[8 + j] = (t81 >> 32) as u32;
					}
					t76 = regs4(t78);
				} else {
					let t82 = i2d811dd0d40d6ed8(l, lid0, t73, x1, 26u32);
					t76 = splat64(t82 as u64);
				}
				let t83 = eq64(t75, t76);
				let t84 = t73 & t83;
				if any(&t84) {
					t22 = t22 | t84;
				}
				let t85: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t73[r], live[r]), t22[r])));
				if any(&t85) {
					let t86 = x12;
					x12 = x12 - t85;
					let t87 = splat(5u32);
					let t88 = i6fd4fd02b9903dc0(l, lid0, t85, t16, t30, x15, t87);
					let t89: R<2>;
					let t90 = bits(&t85);
					if t90.count_ones() <= 2 {
						let t91 = words4(t88);
						let t92 = words2(x16);
						let mut t93 = [0u32; 8];
						let mut t94 = t90;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t91[8 + j] as u64) << 32 | t91[j] as u64) as i64, t92[j]);
							t93[j] = t95;
						}
						t89 = regs2(t93);
					} else {
						let t96 = splat64(x1 as usize as u64);
						t89 = iec951196566f6949(l, lid0, t85, t96, t88, x16);
					}
					x19 = t89;
					let t97 = ceq_r(x19, t13);
					let t98 = t85 & t97;
					{
						let t99 = x10;
						x10 = x10 - t98;
					}
					let t100 = t85 & !t97;
					{
						let t101 = !x6;
						let t102 = splat(6u32);
						let t103 = cne_r(x19, t102);
						let t104 = t101 & t103;
						let t105 = ceq_r(x11, t0);
						let t106 = t104 & t105;
						let t107 = t100 & t106;
						{
							let t108 = splat(3u32);
							x11 = bsl_r(t107, t108, x11);
						}
					}
				}
			}
			let t109 = t20 & live;
			let t110 = i0394297a2d3236d8(l, lid0, t109, x0, x4, x5, x7, x13, x14);
			x15 = bsl_r(t109, t110, x15);
		}
		let t111 = splat64(((-1i32) as i64) as u64);
		let t112 = splat64(((-1i32) as i64) as u64);
		x20 = i0fef4c6c6236848c(l, lid0, live, x0, x4, x5, t111, t112);
		let t113 = splat(64u32);
		let t114 = cgt_r(x8, t113);
		let t115 = live & t114;
		{
			x11 = bsl_r(t115, t18, x11);
		}
		let t116 = live & !t114;
		{
			let t117 = splat(16u32);
			let t118 = cgt_r(x20, t117);
			let t119 = ceq_r(x11, t0);
			let t120 = t118 & t119;
			let t121 = t116 & t120;
			{
				let t122 = splat(2u32);
				x11 = bsl_r(t121, t122, x11);
			}
		}
		let t123 = cne_r(x11, t0);
		let t124 = live & t123;
		if any(&t124) {
			let t125 = x3 + t8;
			let t126 = words2(t125);
			stj_u32(t124, x11, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			live = live & !t124;
		}
		if any(&live) {
			let mut t127 = Z2;
			let t128 = live & x6;
			let t129 = live & !x6;
			{
				t127 = bsl_r(t128, t0, t127);
			}
			{
				t127 = bsl_r(t129, t18, t127);
			}
			x21 = t127;
			let t130 = x8 + x21;
			let t131 = t130 + t18;
			let t132 = t5 * t131;
			let t133 = t8 + t132;
			let t134 = x9 + x20;
			let t135 = t2 * t134;
			let t136 = t133 + t135;
			let t137 = words2(x3);
			stj_u32(live, t136, |j| (x1 as *mut u8).add(t137[j] as usize * 1));
			let mut t138 = Z2;
			let t139 = live & x6;
			let t140 = live & !x6;
			{
				t138 = bsl_r(t139, t18, t138);
			}
			{
				let t141 = splat(2u32);
				let t142 = t141 + x12;
				t138 = bsl_r(t140, t142, t138);
			}
			let t143 = x3 + t2;
			let t144 = words2(t143);
			stj_u32(live, t138, |j| (x1 as *mut u8).add(t144[j] as usize * 1));
			let t145 = x8 + x21;
			let t146: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((16u32 & 31) as i32))));
			let t147 = t145 | t146;
			let t148 = x3 + t5;
			let t149 = words2(t148);
			stj_u32(live, t147, |j| (x1 as *mut u8).add(t149[j] as usize * 1));
		}
	}
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn i9c95cad1ff42e2de(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(56u64 as u32) as u32;
	return res;
}

/// `enc_cost`.
pub(super) unsafe fn i9c96b105f4263a37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: bool) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i7e41c95dae8e91a7(l, lid0, live, x0);
	let t1: u64;
	if x2 {
		let t2 = i7e41c95dae8e91a7(l, lid0, live, x1);
		t1 = t2.wrapping_add(128u64);
	} else {
		t1 = 0u64;
	}
	res = t0.wrapping_add(128u64).wrapping_add(t1);
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i9cbb27088d567736(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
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
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(40u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_8 = id421588afdbe737e(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = ief8c10e3a5df0f8b(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn i9cc8abbf0744de73(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ifbc28ab93f782049(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifbc28ab93f782049(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `text_hex`.
pub(super) unsafe fn i9d202145cd399286(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3: R<2> = lo(x1);
		let t4 = x0 + cat_w(t3, Z2);
		let t5 = lda_u8(t4, t1);
		let t6 = splat(43i32 as u32);
		let t7 = ceq_r(t5, t6);
		t2 = bsl_r(t1, t7, t2);
	}
	let t8 = live & t2;
	{
		let t9 = x1;
		x1 = x1 - t8;
	}
	let t10 = ceq_r(x1, x2);
	let t11 = live & t10;
	{
		let t12 = splat(4294967295u32);
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t13 = live;
		loop {
			let t14 = clt_r(x1, x2);
			t13 = t13 & t14;
			if !any(&t13) { break; }
			let t15: R<2> = lo(x1);
			let t16 = x0 + cat_w(t15, Z2);
			x4 = lda_u8(t16, t13);
			let t17 = splat(48u32);
			let t18 = x4 - t17;
			let t19 = splat(10u32);
			let t20 = clt_r(t18, t19);
			let mut t21 = Z2;
			let t22 = t13 & t20;
			let t23 = t13 & !t20;
			{
				let t24 = x4 - t17;
				t21 = bsl_r(t22, t24, t21);
			}
			{
				let t25 = splat(32u32);
				let t26 = x4 | t25;
				let t27 = splat(97u32);
				let t28 = t26 - t27;
				let t29 = splat(6u32);
				let t30 = clt_r(t28, t29);
				let mut t31 = Z2;
				let t32 = t23 & t30;
				let t33 = t23 & !t30;
				{
					let t34 = x4 | t25;
					let t35 = t34 - t27;
					let t36 = t35 + t19;
					t31 = bsl_r(t32, t36, t31);
				}
				{
					let t37 = splat(16u32);
					t31 = bsl_r(t33, t37, t31);
				}
				t21 = bsl_r(t23, t31, t21);
			}
			x5 = t21;
			let t38 = splat(16u32);
			let t39 = ceq_r(x5, t38);
			let t40 = t13 & t39;
			{
				let t41 = splat(4294967295u32);
				res = bsl_r(t40, t41, res);
				live = live & !t40;
			}
			let t42 = t13 & live;
			if any(&t42) {
				let t43 = x3 * splat64(16u64);
				let t44: R<2> = lo(x5);
				let t45 = t43 + cat_w(t44, Z2);
				x3 = bsl_w(t42, t45, x3);
				let t46 = lt64(splat64(4294967295u64), x3);
				let t47 = t42 & t46;
				{
					let t48 = splat(4294967295u32);
					res = bsl_r(t47, t48, res);
					live = live & !t47;
				}
			}
			let t49 = t13 & live;
			let t50 = splat(1u32);
			let t51 = x1 + t50;
			let t52 = x1;
			x1 = t51;
			t13 = t13 & live;
		}
		if any(&live) {
			let t53: R<2> = lo(x3);
			res = bsl_r(live, t53, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_mark_groups`.
pub(super) unsafe fn i9d3cf762b0b59a8f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = ib9586f6cc7133904(l, lid0, live, x0, x3);
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
			x6 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x7 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
			x9 = 0u32;
			x10 = 0u32;
			x11 = 0u32;
			x12 = 0u32;
			loop {
				if !(x12 < x6) { break; }
				x13 = (x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x12)))) as u64) as usize) as *const u32).read_unaligned();
				if ((x13) == (6u32)) {
					x9 = 1u32;
				}
				if ((x13) == (1u32)) {
					x10 = x10 | 1u32.wrapping_shl(x12 as u32);
				}
				let t1 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let mut t2: bool = (x7 & 255u32) == 255u32;
			if t2 {
				t2 = x9 == 0u32;
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x10 != 0u32;
			}
			let mut t4: bool = t3;
			if t4 {
				t4 = x8 != 4294967295u32;
			}
			if t4 {
				x14 = x5;
				let t5: u32;
				if ((((x2).wrapping_sub(1u32)).wrapping_sub(x4)) < (8u32)) {
					t5 = x2.wrapping_sub(1u32).wrapping_sub(x4);
				} else {
					t5 = 8u32;
				}
				x15 = t5;
				x16 = 1u32;
				't6: loop {
					if !(x16 <= x15) { break; }
					x17 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
					x18 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					let mut t7: bool = x17 != 3u32;
					if t7 {
						t7 = x17 != 4u32;
					}
					let mut t8: bool = t7;
					if t8 {
						t8 = x17 != 5u32;
					}
					if t8 {
						break 't6;
					}
					let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x14, x8, 1u32);
					x19 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
					let mut t10: bool = x17 == 3u32;
					if t10 {
						t10 = (x18.wrapping_shr(16u32 as u32) & 1u32) == 0u32;
					}
					let mut t11: bool = t10;
					if t11 {
						t11 = (x18 & 255u32) == 255u32;
					}
					let mut t12: bool = t11;
					if t12 {
						let t13 = i88a97e9b578f12f3(l, lid0, live, x0, x14);
						t12 = !t13;
					}
					let mut t14: bool = t12;
					if t14 {
						t14 = x19 != 0u32;
					}
					let mut t15: bool = t14;
					if t15 {
						let t16 = ic0f7c4606b1d1be4(l, lid0, live, x0, x14, x8, 0u32);
						t15 = (t16 & x10) == x10;
					}
					if t15 {
						x11 = x11 | 1u32.wrapping_shl(x16.wrapping_sub(1u32) as u32);
					}
					x14 = ib9586f6cc7133904(l, lid0, live, x0, x14);
					let t17 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x7 & (!33423360u32)) | x11.wrapping_shl(17u32 as u32));
		}
		x3 = x5;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `layer_serves`.
pub(super) unsafe fn i9d3d6e130e646e21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x3 = x2 <= a0;
	x4 = 0u32;
	loop {
		let mut t0: bool = x4 < x2;
		if t0 {
			t0 = x3;
		}
		if !t0 { break; }
		x3 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1.wrapping_shr((4u32.wrapping_mul(x4) as u64) as u32) as u32) & 15u32);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	if x3 {
		res = 1i32 != 0;
		return res;
	}
	let mut t2: bool = x2 == 1u32;
	if t2 {
		t2 = a2 != (0u64 as u64 as usize as *const u8);
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = a3 != 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		let t5 = i628b15295eef7236(l, lid0, live, a2, (x1 as u32) & 15u32);
		t4 = t5 != (0u64 as u64 as usize as *const u8);
	}
	if t4 {
		res = 1i32 != 0;
		return res;
	}
	x5 = 0u32;
	x6 = i8eb4362199b4fe16(l, lid0, live, x0);
	't6: loop {
		if !(x5 < x6) { break; }
		x7 = ic74a0ba20f882411(l, lid0, live, x0, x5);
		x8 = (x7.wrapping_add(0usize) as *const u32).read_unaligned();
		x9 = (x7.wrapping_add(4usize) as *const u32).read_unaligned();
		let mut t7: bool = x9 == 2u32;
		if !t7 {
			t7 = x9 == 3u32;
		}
		let t8: i32;
		if t7 {
			t8 = (x8 >= x2) as i32;
		} else {
			let mut t9: bool = x9 == 0u32;
			if t9 {
				t9 = x8 == x2;
			}
			t8 = t9 as i32;
		}
		x10 = t8 != 0;
		x11 = 0u32;
		loop {
			let mut t10: bool = x11 < x2;
			if t10 {
				t10 = x10;
			}
			if !t10 { break; }
			let t11 = i5420a553dc7525b2(l, lid0, live, x7, x11);
			x10 = t11 == ((x1.wrapping_shr((4u32.wrapping_mul(x11) as u64) as u32) as u32) & 15u32);
			let t12 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		if x10 {
			res = 1i32 != 0;
			return res;
		}
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn i9d514009506246fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `sk_sign`.
pub(super) unsafe fn i9d70ab63abee4082(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = lo(x0) & t0;
	let t2 = eq64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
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

/// `wv_fits`.
pub(super) unsafe fn i9d9c3623d2e545e8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x7 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	x8 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, x5);
	let t0 = ic956504c591253af(l, lid0, splat(u32::MAX), x1, x7, x6);
	let t1 = !t0;
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = splat(if x9 < x8 { u32::MAX } else { 0 });
			t3 = t3 & t4;
			if !any(&t3) { break; }
			let mut t5 = Z2;
			let t6: R<2>;
			let t7 = bits(&t3);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, x9);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i810d499c41928af9(l, lid0, t3, x5, x9);
				t6 = splat(t11);
			}
			x10 = t6;
			let t12 = ix_on(t3, x10);
			let t13 = ld_u32(x0 as *const u8, t12, 1);
			let t14 = splat(3u32);
			let t15 = ceq_r(t13, t14);
			let t16 = t3 & t15;
			if any(&t16) {
				let t17: R<4>;
				let t18 = bits(&t16);
				if t18.count_ones() <= 2 {
					let mut t19 = [0u32; 16];
					let mut t20 = t18;
					while t20 != 0 {
						let j = t20.trailing_zeros() as usize;
						t20 &= t20 - 1;
						let t21 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
						t19[j] = vgetq_lane_u32::<0>(t21[0]);
						t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
					}
					t17 = regs4(t19);
				} else {
					t17 = i7ffdc8a1cb4abf97(l, lid0, t16, x0, x1, x2, x7, x6, x9);
				}
				let t22 = splat(4u32);
				let t23 = x10 + t22;
				let t24 = ix_on(t16, t23);
				let t25 = ld_u32(x0 as *const u8, t24, 1);
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t27 = splat(255u32);
				let t28 = t26 & t27;
				let t29: R<4>;
				let t30 = bits(&t16);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, t31[j]);
						t32[j] = vgetq_lane_u32::<0>(t34[0]);
						t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
					}
					t29 = regs4(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					let t36 = splat64(x2 as u64);
					let t37 = splat(x7);
					let t38 = splat(x6);
					t29 = i1b02496bc9307979(l, lid0, t16, x0, t35, t36, t37, t38, t28);
				}
				let t39 = ne64(t17, t29);
				let t40 = t16 & t39;
				{
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t40, t41, res);
					live = live & !t40;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t5[r])));
				if any(&t42) {
					t5 = t5 | t42;
				}
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t5[r])));
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x10);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = if t49 { u32::MAX } else { 0 };
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i6fc59f1b4ef46230(l, lid0, t43, t50, x10);
				}
				let t51 = t43 & t44;
				let mut t52: R<2> = t44;
				if any(&t51) {
					let t53: R<4>;
					let t54 = bits(&t51);
					if t54.count_ones() <= 2 {
						let mut t55 = [0u32; 16];
						let mut t56 = t54;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
							t55[8 + j] = vgetq_lane_u32::<0>(t57[2]);
						}
						t53 = regs4(t55);
					} else {
						t53 = i7ffdc8a1cb4abf97(l, lid0, t51, x0, x1, x2, x7, x6, x9);
					}
					let t58: R<4>;
					let t59 = bits(&t51);
					if t59.count_ones() <= 2 {
						let t60 = words2(x10);
						let mut t61 = [0u32; 16];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i0c51d6f7f200e446(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t60[j]);
							t61[j] = vgetq_lane_u32::<0>(t63[0]);
							t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
						}
						t58 = regs4(t61);
					} else {
						let t64 = splat64(x1 as usize as u64);
						let t65 = splat64(x2 as u64);
						let t66 = splat(x4);
						t58 = iead073cef3f67566(l, lid0, t51, x0, t64, t65, x3, t66, x10);
					}
					let t67 = ne64(t53, t58);
					t52 = bsl_r(t51, t67, t52);
				}
				let t68 = t43 & t52;
				{
					let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t68, t69, res);
					live = live & !t68;
				}
			}
			let t70 = t3 & live;
			let t71 = x9;
			x9 = x9.wrapping_add(1u32);
			t3 = t3 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `own_print`.
pub(super) unsafe fn i9db4fcff398bb2df(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = if6a353ef6075ef4d(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = bsl_w(t0, t7, x4);
		let t8 = t0 & live;
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = lo(t10);
	return res;
}

/// `k0_total`.
#[inline]
pub(super) unsafe fn i9df818d002f3de21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i9e0890bf2a00ed63(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id7d15ff9ae16096e(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `wave_join_scan_items_n`.
#[inline]
pub(super) unsafe fn i9e68a010a06d1685(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_own`.
pub(super) unsafe fn i9e8dcb5503d33112(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i9b39d666f8901092(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x2, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat(24u32);
		let t5 = x2 + t4;
		let t6 = ix_on(t2, t5);
		let t7 = ld_u32(x0 as *const u8, t6, 1);
		let t8 = splat(9u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	let mut t10 = Z2;
	let t11 = live & t3;
	let t12 = live & !t3;
	{
		t10 = bsl_r(t11, x2, t10);
	}
	{
		t10 = bsl_r(t12, t0, t10);
	}
	res = t10;
	return res;
}

/// `wv_given`.
pub(super) unsafe fn i9e906fb89f170cbf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(480u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t63 = i2cc945b1e21eb147(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = i87979ca71af527ca(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 120);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 120);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 120);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 120);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 120);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 120);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 120);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 120);
					let t126 = splat(x6);
					let t127 = i4676da23e769e1d0(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 120);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 120);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 120);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = i4676da23e769e1d0(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = bsl_r(t120, t143, t121);
				}
				let t144 = t95 & t121;
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t144, t145, res);
					live = live & !t144;
				}
				let t146 = t95 & live;
				if any(&t146) {
					let t147 = splat(4u32);
					let t148 = ceq_r(x8, t147);
					let t149 = splat(5u32);
					let t150 = ceq_r(x8, t149);
					let t151 = t148 | t150;
					let t152 = t146 & t151;
					let mut t153: R<2> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 120);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 120);
						let t158 = splat(x6);
						let t159 = i4676da23e769e1d0(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 120);
						let t162: R<4>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = words4(t161);
							let t165 = words2(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = regs4(t166);
						} else {
							t162 = i4cd05dd80ba711de(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = bsl_r(t152, t170, t153);
					}
					let t171 = t146 & t153;
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t171, t172, res);
						live = live & !t171;
					}
				}
				let t173 = t95 & live;
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t175, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rl_n`.
#[inline]
pub(super) unsafe fn i9edaac871c6884e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i9f095f74b44a2752(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i112909fbd6d6a272(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `wv_map_set`.
pub(super) unsafe fn i9f17786d2a79483d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x4, x5b, x5i, x6);
	let t1 = splat(x9);
	x10 = t0 & t1;
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let mut t4 = Z2;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7 = t6 * x10;
		let t8: R<2> = lo(t7);
		x12 = t5 + cat_w(t8, Z2);
		let t9 = addrs_w(x12, t2);
		let t10 = t2 & x7;
		if any(&t10) {
			let t11: R<2>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let t13 = words4(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = regs2(t14);
			} else {
				t11 = ib6e985dd9d3ad122(l, lid0, t10, x12);
			}
			x13 = t11;
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t18 = splat(7u32);
			let t19 = t17 & t18;
			let t20 = ceq_r(t19, x4);
			let t21 = t10 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i1791974d6f570577(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
				t22 = bsl_r(t21, t25, t22);
			}
			let t26 = t10 & t22;
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = words4(x12);
					let t29 = words2(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						id2b74a05461dc3bb(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					i6af184a55b33fc5a(l, lid0, t26, x12, x8);
				}
				live = live & !t26;
			}
		}
		let t31 = t2 & !x7;
		if any(&t31) {
			let t32 = Z2;
			x14 = ife9d57c6dc79fc4e(l, lid0, t31, x12, t32, x8);
			let t33 = splat(4294967295u32);
			let t34 = ceq_r(x14, t33);
			let t35 = t31 & t34;
			if any(&t35) {
				t4 = t4 | t35;
			}
			let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t4[r])));
			if any(&t36) {
				let t37 = ceq_r(x14, t32);
				let t38 = t36 & t37;
				{
					live = live & !t38;
				}
			}
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t4[r])));
		if any(&t39) {
			let t40 = splat(1u32);
			let t41 = x10 + t40;
			let t42 = splat(x9);
			let t43 = t41 & t42;
			x10 = bsl_r(t39, t43, x10);
		}
		let t44 = t2 & live;
		let t45 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = t2 & live;
	}
}

/// `wv_live`.
pub(super) unsafe fn i9f33d5e2d94e8cc3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = cle_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2u32);
		let t5 = ceq_r(x1, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = words4(x0);
				let t10 = words2(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = regs2(t11);
			} else {
				t7 = ifba2ebb051417312(l, lid0, t6, x0, x2);
			}
			let t14 = Z2;
			let t15 = cne_r(t7, t14);
			let t16 = t6 & t15;
			let mut t17: R<2> = t15;
			if any(&t16) {
				let t18: R<2>;
				let t19 = bits(&t16);
				if t19.count_ones() <= 2 {
					let t20 = words4(x0);
					let t21 = words2(x2);
					let mut t22 = [0u32; 8];
					let mut t23 = t19;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = ia8755e6bcf41cdcd(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j]);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t18 = regs2(t22);
				} else {
					t18 = iaf0770190a521fdb(l, lid0, t16, x0, x2);
				}
				let t25 = splat(4294967295u32);
				let t26 = cne_r(t18, t25);
				t17 = bsl_r(t16, t26, t17);
			}
			res = bsl_r(t6, t17, res);
			live = live & !t6;
		}
		if any(&live) {
			let t27 = splat(3u32);
			let t28 = ceq_r(x1, t27);
			let t29 = live & t28;
			if any(&t29) {
				let t30: R<2>;
				let t31 = bits(&t29);
				if t31.count_ones() <= 2 {
					let t32 = words4(x0);
					let t33 = words2(x2);
					let mut t34 = [0u32; 8];
					let mut t35 = t31;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = regs2(t34);
				} else {
					t30 = i2ec516cdbf5d05e8(l, lid0, t29, x0, x2);
				}
				let t37 = t29 & t30;
				let mut t38: R<2> = t30;
				if any(&t37) {
					let t39: R<2>;
					let t40 = bits(&t37);
					if t40.count_ones() <= 2 {
						let t41 = words4(x0);
						let t42 = words2(x2);
						let mut t43 = [0u32; 8];
						let mut t44 = t40;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = ia8755e6bcf41cdcd(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
							t43[j] = vgetq_lane_u32::<0>(t45[0]);
						}
						t39 = regs2(t43);
					} else {
						t39 = iaf0770190a521fdb(l, lid0, t37, x0, x2);
					}
					let t46 = splat(4294967295u32);
					let t47 = cne_r(t39, t46);
					t38 = bsl_r(t37, t47, t38);
				}
				res = bsl_r(t29, t38, res);
				live = live & !t29;
			}
			if any(&live) {
				let t48 = splat(4u32);
				let t49 = ceq_r(x1, t48);
				let t50 = live & t49;
				if any(&t50) {
					let t51: R<2>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let t53 = words4(x0);
						let t54 = words2(x2);
						let mut t55 = [0u32; 8];
						let mut t56 = t52;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i70eaec09a0f80a70(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = t57;
						}
						t51 = regs2(t55);
					} else {
						t51 = i39548da37fca9810(l, lid0, t50, x0, x2);
					}
					let t58 = Z2;
					let t59 = cne_r(t51, t58);
					res = bsl_r(t50, t59, res);
					live = live & !t50;
				}
				if any(&live) {
					let t60 = splat(5u32);
					let t61 = ceq_r(x1, t60);
					let t62 = live & t61;
					if any(&t62) {
						x3 = splat64(0i64 as u64);
						let t63 = i0290408561fa9b4b(l, lid0, t62, x0, x2, &mut x3);
						let t64 = t62 & !t63;
						let mut t65: R<2> = t63;
						if any(&t64) {
							let t66: R<2>;
							let t67 = bits(&t64);
							if t67.count_ones() <= 2 {
								let t68 = words4(x0);
								let t69 = words2(x2);
								let mut t70 = [0u32; 8];
								let mut t71 = t67;
								while t71 != 0 {
									let j = t71.trailing_zeros() as usize;
									t71 &= t71 - 1;
									let t72: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t73 = i5d8f2ef0a7c5d675(l, lid0, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], t72);
									t70[j] = vgetq_lane_u32::<0>(t73[0]);
								}
								t66 = regs2(t70);
							} else {
								let t74 = iota(0u32);
								let t75: R<2> = R(core::array::from_fn(|r| vmulq_u32(t74[r], vdupq_n_u32(24))));
								let t76: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t74[r], vdupq_n_u32(24))));
								let t77 = cat_w(lo(t75), lo(t76));
								let t78 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t77;
								let t79 = cat_w(lo(t78), hi(t78));
								t66 = i7d77d83421986c31(l, lid0, t64, x0, x2, t79);
							}
							t65 = bsl_r(t64, t66, t65);
						}
						res = bsl_r(t62, t65, res);
						live = live & !t62;
					}
					if any(&live) {
						let t80 = Z2;
						let t81 = ceq_r(x2, t80);
						res = bsl_r(live, t81, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i9fa008b4f0859a74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x12: u32 = 0;
	let mut x11 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = x2.wrapping_shr(3u32 as u32);
	x4 = ic915fb6aebd89fd1(l, lid0, live, x0, x1, x3);
	x5 = x3.wrapping_mul(8u32);
	x6 = x2.wrapping_sub(x5);
	if ((x6) == (0u32)) {
		res = splat(x4 as u32);
		return res;
	}
	let t0 = i05d8562f3c727123(l, lid0, live, x0, x1, 1u32);
	if ((t0) == (1u32)) {
		let t1 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 2u32, x5.wrapping_shr(10u32 as u32));
		x7 = id24ad362ddeee67f(l, lid0, live, x0, x1, t1, x5 & 1023u32, 8u32);
		x8 = (!0u64).wrapping_shr((7u32.wrapping_sub(x6).wrapping_mul(8u32) as u64) as u32) & (!255u64);
		x7 = x7 & x8;
		x9 = !x7;
		x10 = (!((x9 & 9187201950435737471u64).wrapping_add(9187201950435737471u64) | x9)) & 9259542123273814144u64;
		if ((((x10) & (x8))) == (0u64)) {
			x7 = (x7 & 71777214294589695u64).wrapping_add(x7.wrapping_shr(8u64 as u32) & 71777214294589695u64);
			x7 = (x7 & 281470681808895u64).wrapping_add(x7.wrapping_shr(16u64 as u32) & 281470681808895u64);
			x7 = (x7 & 4294967295u64).wrapping_add(x7.wrapping_shr(32u64 as u32));
			res = splat(x4.wrapping_add(x7) as u32);
			return res;
		}
	}
	x11 = splat64(x4);
	x12 = x5.wrapping_add(1u32);
	loop {
		if !(x12 <= x2) { break; }
		let t2 = i7403ab9df5a606ff(l, lid0, live, x0, x1, 1u32, x12);
		x11 = x11 + t2;
		let t3 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	res = lo(x11);
	return res;
}

/// `wv_count_before`.
pub(super) unsafe fn i9fa79e2e5708fe68(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x1 as usize as u64);
	x6 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	x7 = ic07e8cda5745deae(l, lid0, live, arg0, x2, x3, x4, x6);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x7, t1);
	let mut t3 = Z4;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat64(0i64 as u64);
		t3 = bsl_w(t4, t6, t3);
	}
	if any(&t5) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = i6fd4fd02b9903dc0(l, lid0, t5, t7, x6, x7, x4);
		t3 = bsl_w(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn i9fb51323be0dcd70(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn i9ffe2023ea0d1fe7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = i27dadecff22edf84(l, lid0, splat(u32::MAX), 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t6, 2u32);
	x13 = t7 as u32;
	x14 = x7.wrapping_add(2u32.wrapping_mul(x10));
	x15 = x3 & 255u32;
	x16 = 9259542123273814144u64;
	x17 = (x15 as u64).wrapping_mul(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	loop {
		if !(x19 < x13) { break; }
		let t8 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x14.wrapping_add(x19), x8);
		x20 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, x26, 8u32);
	let t15 = i994290b359c24673(l, lid0, splat(u32::MAX), x24);
	res = t14 & t15;
	return res;
}

/// `wave_retract_write_items_inner`.
pub(super) unsafe fn ia00306e50d83ee68(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i572007173314cc42(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i572007173314cc42(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `own_of`.
pub(super) unsafe fn ia03c8e1ff5d46667(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 80]; 8] {
	let mut x2 = [[0u8; 80]; 8];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 80));
	let t3 = id485d043f084d5f2(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words2(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 80));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 80));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 48);
	let t11 = ia57580007c500a69(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words2(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 80));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 48);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
	let t22 = words2(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 80));
	let t23 = words2(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn ia03d76c79544e6d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i491086509b327e99(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
			}
			t15 = regs4(t19);
		} else {
			let t22 = splat(5u32);
			t15 = iafb2cfadabd7f763(l, lid0, live, t14, x3, t22);
		}
		let t23: R<2> = lo(t15);
		x4 = t7 + t23;
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words4(t25);
			let t29 = words2(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t26 = regs4(t30);
		} else {
			let t33 = splat(3u32);
			t26 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t33);
		}
		x5 = lo(t26);
		x6 = x4;
		x7 = x4 + x5;
		let mut t34 = live;
		loop {
			let t35 = clt_r(x6, x7);
			t34 = t34 & t35;
			if !any(&t34) { break; }
			let t36 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(-1))));
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			ieed7a9f8320a919b(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<4>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = words4(t40);
				let t44 = words2(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[2]);
				}
				t41 = regs4(t45);
			} else {
				let t48 = splat(1u32);
				t41 = iafb2cfadabd7f763(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<2> = lo(t41);
			let t50 = clt_r(t49, x2);
			let t51 = t34 & t50;
			{
				let t52 = splat(1u32);
				let t53 = x8 + t52;
				x6 = bsl_r(t51, t53, x6);
			}
			let t54 = t34 & !t50;
			{
				x7 = bsl_r(t54, x8, x7);
			}
		}
		let t55 = x4 + x5;
		let t56 = clt_r(x6, t55);
		let t57 = live & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<4>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = words4(t60);
				let t64 = words2(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[2]);
				}
				t61 = regs4(t65);
			} else {
				let t68 = splat(1u32);
				t61 = iafb2cfadabd7f763(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<2> = lo(t61);
			let t70 = ceq_r(t69, x2);
			t58 = bsl_r(t57, t70, t58);
		}
		res = bsl_r(live, t58, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_number`.
pub(super) unsafe fn ia0457a273a0244b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = id24ad362ddeee67f(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = ie952ef4b7529861b(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<4>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = regs4(t4);
	x5 = lo(t2);
	let t8 = ie952ef4b7529861b(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = t9 + x5;
	return res;
}

/// `sk_rank_put`.
pub(super) unsafe fn ia05117e733b86a7c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ia759442367c80db3(l, lid0, live, x1);
	let t0 = id3920262b53e903a(l, lid0, live, x3);
	let t1 = i43d0fbee369d1fce(l, lid0, live, x3);
	let t2 = ib0878767ac240d2f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z2;
	let t6 = words2(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8 = t5 + t7;
	let t9 = words2(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `text_ascii`.
pub(super) unsafe fn ia06205cb649db67e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t2 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn ia07c4a799665ad9e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i41020981979d7b81(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i41020981979d7b81(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `layer_reading`.
pub(super) unsafe fn ia0b44ea8f6c3a923(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut [R<4>; 3]) -> R<2> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = i95b7b1a4dba09098(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 80);
		let t6 = i4bfb639dc8479bf4(l, lid0, t1, t5, x3, x4, &mut (*x2));
		t2 = bsl_r(t1, t6, t2);
	}
	res = t2;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn ia0c79a085aa7fe20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i52ed38ac1854ad4a(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ia03d76c79544e6d7(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `cache_commit_commit_inner`.
pub(super) unsafe fn ia1328bdb65c31fe6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `st_col`.
#[inline]
pub(super) unsafe fn ia1359a0fdae0f49b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(8u32);
	let t3 = t2 + t1;
	let t4 = t0 * t3;
	res = x0 + t4;
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn ia16c03e2c7f14445(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 312);
	let t7 = cge_r(x4, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10: R<2>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words2(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = regs2(t13);
		} else {
			t10 = i102e6ccedea24673(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = bsl_r(t8, t10, t9);
	}
	let mut t16 = Z4;
	let t17 = live & t9;
	let t18 = live & !t9;
	{
		let t19 = splat64(0u64);
		t16 = bsl_w(t17, t19, t16);
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 312);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t22x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(4 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<2> = R([vld1q_u32(t22x.as_ptr().add(0)), vld1q_u32(t22x.as_ptr().add(4))]);
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
		let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = iaffc621f40ccf653(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = bsl_w(t18, t43, t16);
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
	let t50 = t48 + t49;
	let t51: R<2> = lo(t50);
	let t52 = t46 + cat_w(t51, Z2);
	sta_u64(t52, live, t16);
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ia179677e1ebaf64a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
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
				let t11 = i05d8562f3c727123(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13 = ceq_r(t5, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t16: R<2>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words4(x1);
				let t20 = words2(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = iaeda6d3dce6dac8f(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = regs2(t21);
			} else {
				t16 = i8c4b0bf47ab15e17(l, lid0, t14, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25 = x5 & t24;
			let t26: R<4>;
			let t27 = bits(&t14);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words4(x1);
				let t30 = words2(t16);
				let t31 = words2(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = regs4(t32);
			} else {
				t26 = ic65a01c882b55ec6(l, lid0, t14, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37 = t36 - x6;
			let t38 = t37 * t0;
			let t39: R<2> = lo(t38);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47 = t14 & t46;
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = bsl_w(t47, t51, x7);
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = bsl_w(t47, t55, x7);
				let t56 = splat(4294967295u32);
				let t57 = lo(x7) & t56;
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z2) + t58;
				x7 = bsl_w(t47, t59, x7);
				let t60 = x4 + x7;
				let t61: R<2> = lo(t60);
				res = bsl_r(t47, t61, res);
				live = live & !t47;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t12;
			let mut t62 = live;
			loop {
				let t63 = cle_r(x12, x2);
				t62 = t62 & t63;
				if !any(&t62) { break; }
				let t64: R<4>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = words4(x0);
					let t67 = words4(x1);
					let t68 = words2(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i7403ab9df5a606ff(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t69);
				} else {
					t64 = ib08d0af99551e023(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = bsl_w(t62, t72, x11);
				let t73 = t62 & live;
				let t74 = x12 + t12;
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<2> = lo(x11);
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
	}
	res
}

/// `ix_rank`.
pub(super) unsafe fn ia1b9be07b0b0813d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = i5d463299ae7a66c1(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t15 = Z2;
		let t16 = t9 & t13;
		let t17 = t9 & !t13;
		{
			let t18 = splat(1u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = Z2;
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = x5 + t15;
		x5 = bsl_r(t9, t20, x5);
		let t21 = t9 & live;
		let t22 = splat(1u32);
		let t23 = x6 + t22;
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `delta_below`.
pub(super) unsafe fn ia1d39e564367d042(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `probe_next`.
pub(super) unsafe fn ia1e5bde1aff41bb7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 200);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = t3 & t8;
			let mut t10: R<2> = t8;
			if any(&t9) {
				let t11 = ix_on(t9, t4);
				let t12 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t11, 200);
				let t13 = Z2;
				let t14 = cne_r(t12, t13);
				t10 = bsl_r(t9, t14, t10);
			}
			t3 = t3 & t10;
			if !any(&t3) { break; }
			let mut t15 = Z2;
			let t16 = ix_on(t3, t4);
			let t17 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t16, 200);
			let t18 = splat(1u32);
			x1 = t17 - t18;
			let t19 = ix_on(t3, t4);
			let t20 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t19, 200);
			x2 = t20 + x1;
			let t21 = ix_on(t3, t4);
			let t22 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t21, 200);
			let t23 = ix_on(t3, t4);
			let t24 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t23, 200);
			let t25 = splat(4u32);
			let t26 = t25 * x1;
			let t27: R<2> = lo(t26);
			let t28 = t24 + cat_w(t27, Z2);
			let t29 = t22 + t28;
			let t30 = lda_u32(t29, t3);
			let t31 = words2(t4);
			stj_u32(t3, t30, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t31[j] as usize * 200));
			let t32 = ix_on(t3, t4);
			let t33 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t32, 200);
			let t34: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(200))));
			let t35: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(200))));
			let t36 = cat_w(lo(t34), lo(t35));
			let t37 = splat64(x0b as usize as u64) + t36;
			let t38 = cat_w(lo(t37), hi(t37));
			let t39 = if5e561875f91cac8(l, lid0, t3, t38, x0b.wrapping_add(16u64 as usize), x0i, x2, t33);
			let t40 = splat(0i32 as u32);
			let t41 = cne_r(t39, t40);
			let t42 = t3 & !t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(200))));
				let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(200))));
				let t46 = cat_w(lo(t44), lo(t45));
				let t47 = splat64(x0b as usize as u64) + t46;
				let t48 = cat_w(lo(t47), hi(t47));
				let t49 = i59f38709b2d91b80(l, lid0, t42, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t43 = bsl_r(t42, t49, t43);
			}
			let t50 = t3 & t43;
			if any(&t50) {
				t15 = t15 | t50;
			}
			let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t15[r])));
			if any(&t51) {
				let t52 = ix_on(t51, t4);
				let t53 = ld_u64(x0b as *const u8, t52, 200);
				let t54 = ix_on(t51, t4);
				let t55 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t54, 200);
				let t56 = ix_on(t51, t4);
				let t57 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t56, 200);
				let t58 = ic412398ac14b6a1b(l, lid0, t51, t53, t55, t57, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t59 = t51 & t58;
				if any(&t59) {
					let t60 = ix_on(t59, t4);
					let t61 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t60, 200);
					i9495b31cd8f4dbb3(l, lid0, t59, t61, 1u32);
					res = bsl_r(t59, x2, res);
					live = live & !t59;
				}
				let t62: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t15[r])));
				if any(&t62) {
					let t63 = ix_on(t62, t4);
					let t64 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t63, 200);
					ia8fa35be53df36ef(l, lid0, t62, t64, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t65) {
			let mut t66 = t65;
			loop {
				let t67 = iota(x0i);
				let t68 = ix_on(t66, t67);
				let t69 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t68, 200);
				let t70 = ix_on(t66, t67);
				let t71 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t70, 200);
				let t72 = clt_r(t69, t71);
				t66 = t66 & t72;
				if !any(&t66) { break; }
				let mut t73 = Z2;
				let t74 = ix_on(t66, t67);
				let t75 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t74, 200);
				let t76 = splat(1u32);
				let t77 = ceq_r(t75, t76);
				let mut t78 = Z2;
				let t79 = t66 & t77;
				let t80 = t66 & !t77;
				if any(&t79) {
					let t81 = ix_on(t79, t67);
					let t82 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t81, 200);
					let t83 = ix_on(t79, t67);
					let t84 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t83, 200);
					let t85 = ix_on(t79, t67);
					let t86 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t85, 200);
					let t87: R<2>;
					let t88 = bits(&t79);
					if t88.count_ones() <= 2 {
						let t89 = words4(t82);
						let t90 = words2(t84);
						let t91 = words2(t86);
						let mut t92 = [0u32; 8];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, 0u32, t90[j], t91[j]);
							t92[j] = t94;
						}
						t87 = regs2(t92);
					} else {
						t87 = i45359ba2581b44fa(l, lid0, t79, t82, 0u32, t84, t86);
					}
					t78 = bsl_r(t79, t87, t78);
				}
				if any(&t80) {
					let t95 = ix_on(t80, t67);
					let t96 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t95, 200);
					let t97 = splat(4u32);
					let t98 = ceq_r(t96, t97);
					let mut t99 = Z2;
					let t100 = t80 & t98;
					let t101 = t80 & !t98;
					if any(&t100) {
						let t102 = ix_on(t100, t67);
						let t103 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t102, 200);
						let t104: R<2>;
						let t105 = bits(&t100);
						if t105.count_ones() <= 2 {
							let t106 = words2(t103);
							let mut t107 = [0u32; 8];
							let mut t108 = t105;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t106[j]);
								t107[j] = t109;
							}
							t104 = regs2(t107);
						} else {
							let t110: R<2> = R(core::array::from_fn(|r| vmulq_u32(t67[r], vdupq_n_u32(200))));
							let t111: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t67[r], vdupq_n_u32(200))));
							let t112 = cat_w(lo(t110), lo(t111));
							let t113 = splat64(x0b as usize as u64) + t112;
							let t114 = cat_w(lo(t113), hi(t113));
							t104 = if3e458982472362b(l, lid0, t100, t114, t103);
						}
						t99 = bsl_r(t100, t104, t99);
					}
					if any(&t101) {
						let t115 = ix_on(t101, t67);
						let t116 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t115, 200);
						let t117 = splat(5u32);
						let t118 = ceq_r(t116, t117);
						let mut t119 = Z2;
						let t120 = t101 & t118;
						let t121 = t101 & !t118;
						if any(&t120) {
							let t122 = ix_on(t120, t67);
							let t123 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t122, 200);
							let t124 = ix_on(t120, t67);
							let t125 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 200);
							let t126 = ix_on(t120, t67);
							let t127 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t126, 200);
							let t128: R<2> = lo(t127);
							let t129 = t125 + cat_w(t128, Z2);
							let t130 = ix_on(t120, t67);
							let t131 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t130, 200);
							let t132: R<4>;
							let t133 = bits(&t120);
							if t133.count_ones() <= 2 {
								let t134 = words4(t129);
								let t135 = words2(t131);
								let mut t136 = [0u32; 16];
								let mut t137 = t133;
								while t137 != 0 {
									let j = t137.trailing_zeros() as usize;
									t137 &= t137 - 1;
									let t138 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t134[8 + j] as u64) << 32 | t134[j] as u64) as u64 as usize as *const u8, t135[j]);
									let t139: u64 = t138 as u64;
									t136[j] = t139 as u32;
									t136[8 + j] = (t139 >> 32) as u32;
								}
								t132 = regs4(t136);
							} else {
								t132 = i9429ea1a8ac414d9(l, lid0, t120, t129, t131);
							}
							let t140: R<2> = lo(t132);
							let t141 = t123 + t140;
							t119 = bsl_r(t120, t141, t119);
						}
						if any(&t121) {
							let t142 = ix_on(t121, t67);
							let t143 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t142, 200);
							t119 = bsl_r(t121, t143, t119);
						}
						t99 = bsl_r(t101, t119, t99);
					}
					t78 = bsl_r(t80, t99, t78);
				}
				x3 = t78;
				let t144 = ix_on(t66, t67);
				let t145 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t144, 200);
				let t146 = t145;
				let t147 = t145 + t76;
				let t148 = words2(t67);
				stj_u32(t66, t147, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t148[j] as usize * 200));
				let t149 = ix_on(t66, t67);
				let t150 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t149, 200);
				let t151 = clt_r(x3, t150);
				let t152 = t66 & !t151;
				let mut t153: R<2> = t151;
				if any(&t152) {
					let t154 = ix_on(t152, t67);
					let t155 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t154, 200);
					let t156 = cge_r(x3, t155);
					t153 = bsl_r(t152, t156, t153);
				}
				let t157 = t66 & t153;
				if any(&t157) {
					t73 = t73 | t157;
				}
				let t158: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t66[r], live[r]), t73[r])));
				if any(&t158) {
					let t159 = ix_on(t158, t67);
					let t160 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t159, 200);
					let t161 = Z2;
					let t162 = ceq_r(t160, t161);
					let t163 = t158 & t162;
					let mut t164: R<2> = t162;
					if any(&t163) {
						let t165 = ix_on(t163, t67);
						let t166 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t165, 200);
						let t167: R<2> = R(core::array::from_fn(|r| vmulq_u32(t67[r], vdupq_n_u32(200))));
						let t168: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t67[r], vdupq_n_u32(200))));
						let t169 = cat_w(lo(t167), lo(t168));
						let t170 = splat64(x0b as usize as u64) + t169;
						let t171 = cat_w(lo(t170), hi(t170));
						let t172 = if5e561875f91cac8(l, lid0, t163, t171, x0b.wrapping_add(16u64 as usize), x0i, x3, t166);
						let t173 = splat(0i32 as u32);
						let t174 = cne_r(t172, t173);
						t164 = bsl_r(t163, t174, t164);
					}
					let t175 = t158 & t164;
					if any(&t175) {
						let t176 = ix_on(t175, t67);
						let t177 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t176, 200);
						let t178 = words2(t67);
						stj_u32(t175, t177, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t178[j] as usize * 200));
						t73 = t73 | t175;
					}
					let t179: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t158[r], live[r]), t73[r])));
					if any(&t179) {
						let t180 = ix_on(t179, t67);
						let t181 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t180, 200);
						let t182: R<2> = R(core::array::from_fn(|r| vmulq_u32(t67[r], vdupq_n_u32(200))));
						let t183: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t67[r], vdupq_n_u32(200))));
						let t184 = cat_w(lo(t182), lo(t183));
						let t185 = splat64(x0b as usize as u64) + t184;
						let t186 = cat_w(lo(t185), hi(t185));
						let t187 = if5e561875f91cac8(l, lid0, t179, t186, x0b.wrapping_add(16u64 as usize), x0i, x3, t181);
						let t188 = splat(0i32 as u32);
						let t189 = cne_r(t187, t188);
						let t190 = t179 & !t189;
						let mut t191: R<2> = t189;
						if any(&t190) {
							let t192: R<2> = R(core::array::from_fn(|r| vmulq_u32(t67[r], vdupq_n_u32(200))));
							let t193: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t67[r], vdupq_n_u32(200))));
							let t194 = cat_w(lo(t192), lo(t193));
							let t195 = splat64(x0b as usize as u64) + t194;
							let t196 = cat_w(lo(t195), hi(t195));
							let t197 = i59f38709b2d91b80(l, lid0, t190, t196, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t191 = bsl_r(t190, t197, t191);
						}
						let t198 = t179 & t191;
						if any(&t198) {
							let t199 = ix_on(t198, t67);
							let t200 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t199, 200);
							i9495b31cd8f4dbb3(l, lid0, t198, t200, 1u32);
							t73 = t73 | t198;
						}
						let t201: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t179[r], live[r]), t73[r])));
						if any(&t201) {
							let t202 = ix_on(t201, t67);
							let t203 = ld_u64(x0b as *const u8, t202, 200);
							let t204 = ix_on(t201, t67);
							let t205 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t204, 200);
							let t206 = ix_on(t201, t67);
							let t207 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t206, 200);
							let t208 = ic412398ac14b6a1b(l, lid0, t201, t203, t205, t207, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t209 = t201 & t208;
							if any(&t209) {
								let t210 = ix_on(t209, t67);
								let t211 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t210, 200);
								i9495b31cd8f4dbb3(l, lid0, t209, t211, 1u32);
								res = bsl_r(t209, x3, res);
								live = live & !t209;
							}
							let t212: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t201[r], live[r]), t73[r])));
							if any(&t212) {
								let t213 = ix_on(t212, t67);
								let t214 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t213, 200);
								ia8fa35be53df36ef(l, lid0, t212, t214, 1u32);
							}
						}
					}
				}
				t66 = t66 & live;
			}
			let t215: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t65[r], live[r]), t2[r])));
			if any(&t215) {
				let t216 = iota(x0i);
				let t217 = ix_on(t215, t216);
				let t218 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t217, 200);
				let t219 = splat(4294967295u32);
				let t220 = ceq_r(t218, t219);
				let t221 = t215 & t220;
				{
					res = bsl_r(t221, t219, res);
					live = live & !t221;
				}
				let t222: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t215[r], live[r]), t2[r])));
				if any(&t222) {
					let t223 = ix_on(t222, t216);
					let t224 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t223, 200);
					i43eee77e4274d0b8(l, lid0, t222, x0b, x0i, t224);
				}
			}
		}
		let t225 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `ch_loc_src`.
#[inline]
pub(super) unsafe fn ia25fcd562dabfb73(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `own_len`.
pub(super) unsafe fn ia2646bef3643259a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 312);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 312);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words4(t12);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = if7097fcf22841b78(l, lid0, t6, t12, t14);
		}
		t4 = bsl_r(t6, t15, t4);
	}
	res = t4;
	return res;
}

/// `rr_of`.
pub(super) unsafe fn ia2e3f19ac9a8f2c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>, x6: *const u8) -> [[u8; 176]; 8] {
	let mut x7 = [[0u8; 176]; 8];
	let mut live = k;
	let mut res: [[u8; 176]; 8] = [[0u8; 176]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 176));
	let t3 = x2 + x3;
	let t4 = words2(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 176));
	let t5 = words2(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 176));
	let t6 = splat64(x6 as usize as u64);
	let t7 = words2(t1);
	stj_u64(live, t6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 176));
	let t8 = splat64(0u64);
	let t9 = words2(t1);
	stj_u64(live, t8, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t9[j] as usize * 176));
	let t10 = ix_on(live, t1);
	let t11 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t10, 176);
	let t12: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(176))));
	let t13: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(176))));
	let t14 = cat_w(lo(t12), lo(t13));
	let t15 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as usize as u64) + t14;
	let t16 = cat_w(lo(t15), hi(t15));
	i9b2a1f29c1efe9b5(l, lid0, live, t11, x4, t16);
	for j in 0..8 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn ia3677a19816c1d78(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = ibab39278e060a853(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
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
		let t5 = sx64(x3);
		let t6 = cat_w(lo(x2), Z2);
		let t7 = splat64(((-1i32) as i64) as u64);
		i72022d2461ad8206(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t6, t5, t7, x4, x7);
		x9 = id7b7b92daa0cd349(l, lid0, live, &mut (*x0), x5, 30u32);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(x9, t8);
		let mut t10 = Z2;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			t10 = bsl_r(t11, t8, t10);
		}
		if any(&t12) {
			let t13 = ic388068fb0cff2e0(l, lid0, t12, &mut (*x0), x1b, x1i, x2, x3, x9, &mut (*x6));
			t10 = bsl_r(t12, t13, t10);
		}
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

