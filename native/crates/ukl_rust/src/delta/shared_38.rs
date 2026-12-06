//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_count_items_inner`.
pub(super) unsafe fn ic84dfa98d00b3c9a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic1dd3c241c787206(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic1dd3c241c787206(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_run_bucket`.
pub(super) unsafe fn ic8791be32aa14d85(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 120);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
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
				let t18 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = regs2(t16);
		} else {
			t12 = ife986f66a3317ca9(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i74cc5bcae0ac2465(l, lid0, live, x4);
		}
		let t26: R<2> = lo(t20);
		let t27 = x5 + cat_w(t26, Z2);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30 = clt_r(t29, x9);
			let t31 = ceq_r(x7, t19);
			let t32 = t30 & t31;
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33: R<2>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = words4(x5);
				let t36 = words2(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(x8);
				t33 = i67c4fd54a45ab1bb(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41 = ceq_r(t33, x2);
			let t42 = t28 & t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = words4(x5);
					let t47 = words2(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = regs2(t48);
				} else {
					let t51 = splat(x8);
					t44 = i67c4fd54a45ab1bb(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52 = ceq_r(t44, x6);
				t43 = bsl_r(t42, t52, t43);
			}
			let t53 = t28 & t43;
			{
				let t54 = splat(x8);
				x7 = bsl_r(t53, t54, x7);
			}
			let t55 = t28 & live;
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57 = ceq_r(x7, t19);
		let t58 = live & t57;
		{
			res = bsl_r(t58, t19, res);
			live = live & !t58;
		}
		if any(&live) {
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t60 = x2 | t59;
			let t61 = splat(2654435769u32);
			x10 = t61 ^ t60;
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 120);
				let t65: R<2>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = words4(t64);
					let t68 = words2(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = regs2(t69);
				} else {
					t65 = icbe997ebadc373c4(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73 = clt_r(t72, t65);
				t62 = t62 & t73;
				if !any(&t62) { break; }
				let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t75 = splat(1u32);
				let t76 = t74 & t75;
				let t77 = cne_r(t76, t4);
				let t78 = t62 & t77;
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = words2(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat(x11);
						t79 = ia1359a0fdae0f49b(l, lid0, t78, x1, t85);
					}
					let t86 = idec66320c88c271f(l, lid0, t78, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = words2(x10);
						let t90 = words4(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						t87 = i025fb9e8d7c8f80d(l, lid0, t78, x10, t86);
					}
					x10 = bsl_r(t78, t87, x10);
				}
				let t94 = t62 & live;
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x10 = x10 ^ t96;
			let t97: R<2>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = words4(x5);
				let t100 = words2(x4);
				let t101 = words2(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = regs2(t102);
			} else {
				t97 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t97, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x5);
				let t108 = words2(x4);
				let t109 = words2(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = regs2(t110);
			} else {
				t105 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<2>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = words4(x5);
				let t116 = words2(x4);
				let t117 = words2(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122 = t113 - t121;
			let t123 = x10 & t122;
			let t124 = splat(4u32);
			let t125 = t124 * t123;
			let t126 = t105 + t125;
			res = bsl_r(live, t126, res);
			live = live & !live;
		}
	}
	res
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

/// `phase_encplan`.
pub(super) unsafe fn ic9107c25d8cd3ed5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let [mut x9, mut x29] = [Z2; 2];
	let [mut x25, mut x26, mut x24_0, mut x24_8] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(80usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(80usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(80usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(80usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(80usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = ib6441c6d05f1949b(l, lid0, live, x0.wrapping_add(80usize), x4, x5);
			let t1 = if8cd1d344a5c367a(l, lid0, live, x0.wrapping_add(80usize), x4, x5);
			ibf85660c8c9149d4(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(80usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = ie0ed307f4b175115(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(80usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = t12 & t13;
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15 = x9 + t14;
				let t16: R<2>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = regs2(t18);
				} else {
					let t21 = ic93a6a85e86a1c42(l, lid0, t12, x0.wrapping_add(80usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = i0c792eab0a3eda2b(l, lid0, t12, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z2;
				let t24 = i31152829ae00169e(l, lid0, t12, x1, x0.wrapping_add(80usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
				let t25 = !t24;
				let t26 = t12 & t25;
				{
					live = live & !t26;
				}
				let t27 = t12 & live;
				let t28 = x10;
				x10 = x10.wrapping_add(1u32);
				t12 = t12 & live;
			}
			let t29 = t4 & live;
			let t30 = x8;
			x8 = x8.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			return;
		}
	}
	if any(&live) {
		x11 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(32u32), 8u32);
		x12 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(40u32), 8u32);
		x13 = 0u32;
		let mut t31 = live;
		loop {
			let t32 = splat(if x13 < (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = t31 & t32;
			if !any(&t31) { break; }
			let mut t33 = Z2;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(80usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(80usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<2>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 8];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = regs2(t36);
				} else {
					let t39 = ic93a6a85e86a1c42(l, lid0, t31, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = iedf2deec86078285(l, lid0, t31, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<2>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 8];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = regs2(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ic93a6a85e86a1c42(l, lid0, t31, x0.wrapping_add(80usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50 = t41 + t49;
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(80usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = i708b60f102502794(l, lid0, t31, t40.as_ptr(), t52);
				let t54 = iota(0u32);
				let t55 = ix_on(t31, t54);
				let t56 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = splat(5u32);
				let t58 = ceq_r(t56, t57);
				let mut t59 = Z2;
				let t60 = t31 & t58;
				let t61 = t31 & !t58;
				{
					let t62 = splat(2u32);
					t59 = bsl_r(t60, t62, t59);
				}
				{
					let t63 = Z2;
					t59 = bsl_r(t61, t63, t59);
				}
				let t64 = ix_on(t31, t54);
				let t65 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t64, 64);
				let t66 = ceq_r(t65, t57);
				let mut t67 = Z2;
				let t68 = t31 & t66;
				let t69 = t31 & !t66;
				{
					let t70 = splat(x15);
					t67 = bsl_r(t68, t70, t67);
				}
				{
					let t71 = Z2;
					t67 = bsl_r(t69, t71, t67);
				}
				let t72 = splat(x14.wrapping_add(8u32));
				let t73 = i38547f50d150f692(l, lid0, t31, x1, x0.wrapping_add(80usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
				let t74 = !t73;
				let t75 = t31 & t74;
				{
					live = live & !t75;
				}
				let t76: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t33[r])));
				if any(&t76) {
					t33 = t33 | t76;
				}
			}
			let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t33[r])));
			if any(&t77) {
				let t78: R<2>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = regs2(t80);
				} else {
					let t83 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<2>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = regs2(t87);
				} else {
					let t90 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = iedf2deec86078285(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = bsl_w(t77, t92, x24_0);
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = bsl_w(t77, t93, x24_8);
				x25 = x24_8 - x24_0;
				let mut t94 = splat(if (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned() >= 2u32 { u32::MAX } else { 0 });
				if ((((x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned()) >= (2u32))) {
					let t95 = lt64s(x24_8, x24_0);
					let mut t96 = Z2;
					let t97 = t77 & t95;
					let t98 = t77 & !t95;
					{
						let t99 = splat(0i32 as u32);
						t96 = bsl_r(t97, t99, t96);
					}
					{
						let t100 = ge64(x25, splat64(1u64.wrapping_shl(18u64 as u32)));
						let t101: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t100[r])));
						t96 = bsl_r(t98, t101, t96);
					}
					t94 = tst_r(t96, t96);
				}
				let t102 = t94 & t77;
				if any(&t102) {
					let t103: R<4>;
					let t104 = bits(&t77);
					if t104.count_ones() <= 2 {
						let mut t105 = [0u32; 16];
						let mut t106 = t104;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							let t108: u64 = t107;
							t105[j] = t108 as u32;
							t105[8 + j] = (t108 >> 32) as u32;
						}
						t103 = regs4(t105);
					} else {
						let t109 = i9c96b105f4263a37(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
						t103 = splat64(t109);
					}
					x26 = bsl_w(t77, t103, x26);
					let t110: R<2>;
					let t111 = bits(&t77);
					if t111.count_ones() <= 2 {
						let mut t112 = [0u32; 8];
						let mut t113 = t111;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 1u32);
							t112[j] = t114;
						}
						t110 = regs2(t112);
					} else {
						let t115 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 1u32);
						t110 = splat(t115);
					}
					let t116 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t110);
					let t117: R<2>;
					let t118 = bits(&t77);
					if t118.count_ones() <= 2 {
						let mut t119 = [0u32; 8];
						let mut t120 = t118;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 2u32);
							t119[j] = t121;
						}
						t117 = regs2(t119);
					} else {
						let t122 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 2u32);
						t117 = splat(t122);
					}
					let t123 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t117);
					let t124: R<4>;
					let t125 = bits(&t77);
					if t125.count_ones() <= 2 {
						let mut t126 = [0u32; 16];
						let mut t127 = t125;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							let t129: u64 = t128;
							t126[j] = t129 as u32;
							t126[8 + j] = (t129 >> 32) as u32;
						}
						t124 = regs4(t126);
					} else {
						let t130 = i9c96b105f4263a37(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
						t124 = splat64(t130);
					}
					let t131 = lt64(t124, x26);
					let t132 = t131 & t77;
					if any(&t132) {
						let t133: R<4>;
						let t134 = bits(&t77);
						if t134.count_ones() <= 2 {
							let mut t135 = [0u32; 16];
							let mut t136 = t134;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
								let t138: u64 = t137;
								t135[j] = t138 as u32;
								t135[8 + j] = (t138 >> 32) as u32;
							}
							t133 = regs4(t135);
						} else {
							let t139 = i9c96b105f4263a37(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							t133 = splat64(t139);
						}
						x26 = bsl_w(t77, t133, x26);
						if any(&t77) { core::ptr::copy(t116.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
						if any(&t77) { core::ptr::copy(t123.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
						x20 = 18u32;
						x22 = 1u32;
						x23 = 2u32;
					}
					let t140: R<2>;
					let t141 = bits(&t77);
					if t141.count_ones() <= 2 {
						let mut t142 = [0u32; 8];
						let mut t143 = t141;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = idafac2e6b2f1e769(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
							t142[j] = t144;
						}
						t140 = regs2(t142);
					} else {
						let t145 = idafac2e6b2f1e769(l, lid0, t77, x3, (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t140 = splat(t145);
					}
					x29 = t140;
					let t146 = Z2;
					let t147 = cne_r(x29, t146);
					let t148 = t147 & t77;
					if any(&t148) {
						let t149 = splat(2u32);
						let t150 = ceq_r(x29, t149);
						let t151 = t77 & !t150;
						let mut t152: R<2> = t150;
						if any(&t151) {
							let t153: R<2>;
							let t154 = bits(&t151);
							if t154.count_ones() <= 2 {
								let mut t155 = [0u32; 8];
								let mut t156 = t154;
								while t156 != 0 {
									let j = t156.trailing_zeros() as usize;
									t156 &= t156 - 1;
									let t157 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
									t155[j] = t157;
								}
								t153 = regs2(t155);
							} else {
								let t158 = ic93a6a85e86a1c42(l, lid0, t151, x0.wrapping_add(80usize), x13, 0u32, 0u32);
								t153 = splat(t158);
							}
							let t159 = splat(88u32);
							let t160 = t153 + t159;
							let t161 = ix_on(t151, t160);
							let t162 = ld_u32((x0.wrapping_add(80usize) as *const *const u8).read_unaligned() as *const u8, t161, 1);
							let t163 = ceq_r(t162, t146);
							t152 = bsl_r(t151, t163, t152);
						}
						let t164 = t152 & t77;
						if any(&t164) {
							let t165: R<2>;
							let t166 = bits(&t77);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 3u32);
									t167[j] = t169;
								}
								t165 = regs2(t167);
							} else {
								let t170 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 3u32);
								t165 = splat(t170);
							}
							let t171 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t165);
							let t172: R<4>;
							let t173 = bits(&t77);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 16];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									let t177: u64 = t176;
									t174[j] = t177 as u32;
									t174[8 + j] = (t177 >> 32) as u32;
								}
								t172 = regs4(t174);
							} else {
								let t178 = i9c96b105f4263a37(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
								t172 = splat64(t178);
							}
							let t179 = lt64(t172, x26);
							let t180 = t179 & t77;
							if any(&t180) {
								let t181: R<4>;
								let t182 = bits(&t77);
								if t182.count_ones() <= 2 {
									let mut t183 = [0u32; 16];
									let mut t184 = t182;
									while t184 != 0 {
										let j = t184.trailing_zeros() as usize;
										t184 &= t184 - 1;
										let t185 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
										let t186: u64 = t185;
										t183[j] = t186 as u32;
										t183[8 + j] = (t186 >> 32) as u32;
									}
									t181 = regs4(t183);
								} else {
									let t187 = i9c96b105f4263a37(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									t181 = splat64(t187);
								}
								x26 = bsl_w(t77, t181, x26);
								if any(&t77) { core::ptr::copy(t171.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
								x20 = 0u32;
								x21 = 1u32;
								x22 = 3u32;
							}
						}
						let t188: R<2>;
						let t189 = bits(&t77);
						if t189.count_ones() <= 2 {
							let mut t190 = [0u32; 8];
							let mut t191 = t189;
							while t191 != 0 {
								let j = t191.trailing_zeros() as usize;
								t191 &= t191 - 1;
								let t192 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 4u32);
								t190[j] = t192;
							}
							t188 = regs2(t190);
						} else {
							let t193 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 4u32);
							t188 = splat(t193);
						}
						let t194 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t188);
						let t195: R<2>;
						let t196 = bits(&t77);
						if t196.count_ones() <= 2 {
							let mut t197 = [0u32; 8];
							let mut t198 = t196;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 5u32);
								t197[j] = t199;
							}
							t195 = regs2(t197);
						} else {
							let t200 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 5u32);
							t195 = splat(t200);
						}
						let t201 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t195);
						let t202: R<4>;
						let t203 = bits(&t77);
						if t203.count_ones() <= 2 {
							let mut t204 = [0u32; 16];
							let mut t205 = t203;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
								let t207: u64 = t206;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t202 = regs4(t204);
						} else {
							let t208 = i9c96b105f4263a37(l, lid0, t77, t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
							t202 = splat64(t208);
						}
						let t209 = lt64(t202, x26);
						let t210 = t209 & t77;
						if any(&t210) {
							if any(&t77) { core::ptr::copy(t194.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(t201.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							x20 = 18u32;
							x21 = 1u32;
							x22 = 4u32;
							x23 = 5u32;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t211 = i8ea6fdb270f5556f(l, lid0, t77, x1, x0.wrapping_add(80usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t212 = !t211;
				let t213 = t77 & t212;
				{
					live = live & !t213;
				}
				let t214: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t33[r])));
				if any(&t214) {
					let mut t215 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t216 = i8ea6fdb270f5556f(l, lid0, t214, x1, x0.wrapping_add(80usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t215 = !t216;
					}
					let t217 = t214 & t215;
					{
						live = live & !t217;
					}
				}
			}
			let t218 = t31 & live;
			let t219 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = t31 & live;
		}
		if any(&live) {
			x33 = 0u32;
			let mut t220 = live;
			loop {
				let t221 = splat(if x33 < (x0.wrapping_add(80usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t220 = t220 & t221;
				if !any(&t220) { break; }
				x34 = x12.wrapping_add(x33.wrapping_mul(200u32));
				let t222: R<2>;
				let t223 = bits(&t220);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 8];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = if8cd1d344a5c367a(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x33, 0u32);
						t224[j] = t226;
					}
					t222 = regs2(t224);
				} else {
					let t227 = if8cd1d344a5c367a(l, lid0, t220, x0.wrapping_add(80usize), x33, 0u32);
					t222 = splat(t227);
				}
				let t228 = i0c792eab0a3eda2b(l, lid0, t220, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t222);
				let t229 = i8ea6fdb270f5556f(l, lid0, t220, x1, x0.wrapping_add(80usize), x34.wrapping_add(8u32), t228.as_ptr(), 1u32, x33, 0u32, 0u32, arg5);
				let t230 = !t229;
				let t231 = t220 & t230;
				{
					live = live & !t231;
				}
				let t232 = t220 & live;
				if any(&t232) {
					let t233: R<2>;
					let t234 = bits(&t232);
					if t234.count_ones() <= 2 {
						let mut t235 = [0u32; 8];
						let mut t236 = t234;
						while t236 != 0 {
							let j = t236.trailing_zeros() as usize;
							t236 &= t236 - 1;
							let t237 = if8cd1d344a5c367a(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x33, 1u32);
							t235[j] = t237;
						}
						t233 = regs2(t235);
					} else {
						let t238 = if8cd1d344a5c367a(l, lid0, t232, x0.wrapping_add(80usize), x33, 1u32);
						t233 = splat(t238);
					}
					let t239 = i0c792eab0a3eda2b(l, lid0, t232, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t233);
					let t240 = i8ea6fdb270f5556f(l, lid0, t232, x1, x0.wrapping_add(80usize), x34.wrapping_add(72u32), t239.as_ptr(), 1u32, x33, 1u32, 0u32, arg5);
					let t241 = !t240;
					let t242 = t232 & t241;
					{
						live = live & !t242;
					}
					let t243 = t232 & live;
					if any(&t243) {
						let t244: R<2>;
						let t245 = bits(&t243);
						if t245.count_ones() <= 2 {
							let mut t246 = [0u32; 8];
							let mut t247 = t245;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
								let t249 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), t248, 0u32, 0u32);
								t246[j] = t249;
							}
							t244 = regs2(t246);
						} else {
							let t250: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
							let t251 = ic93a6a85e86a1c42(l, lid0, t243, x0.wrapping_add(80usize), t250, 0u32, 0u32);
							t244 = splat(t251);
						}
						let t252 = i0c792eab0a3eda2b(l, lid0, t243, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t244);
						let t253: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
						let t254 = i8ea6fdb270f5556f(l, lid0, t243, x1, x0.wrapping_add(80usize), x34.wrapping_add(136u32), t252.as_ptr(), 0u32, t253, 0u32, 0u32, arg5);
						let t255 = !t254;
						let t256 = t243 & t255;
						{
							live = live & !t256;
						}
					}
				}
				let t257 = t220 & live;
				let t258 = x33;
				x33 = x33.wrapping_add(1u32);
				t220 = t220 & live;
			}
		}
	}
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

/// `ow_same`.
pub(super) unsafe fn ic96277abcc26489d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i0ba7b4dab29edcfb(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i0ba7b4dab29edcfb(l, lid0, t0, x0b, x0i, x2, t7);
		let t9 = ne64(t5, t8);
		let t10 = t0 & t9;
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t0 & live;
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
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

/// `wv_stride`.
#[inline]
pub(super) unsafe fn ic989400e34b835cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 4u32.wrapping_add((x0.wrapping_add(528usize) as *const u32).read_unaligned());
	return res;
}

/// `ch_step_term`.
pub(super) unsafe fn ic98e7ffd3d19992c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: R<2>, x6: &mut R<4>) -> R<2> {
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = i71c34491d04b3719(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<4>; 1]))[0] = bsl_w(live, t0, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<4>; 1]))[0]);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x7, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = Z2;
		t3 = bsl_r(t4, t6, t3);
	}
	if any(&t5) {
		let t7 = cat_w(lo(x7), Z2);
		let t8 = ic09a6fd44be45b2f(l, lid0, t5, x0, x2, t7, &mut (*x6));
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `wv_xval`.
pub(super) unsafe fn ic9b97e9d7f04a14e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3: R<2> = lo(x1);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7 = ceq_r(t5, t6);
	let mut t8 = Z4;
	let t9 = live & t7;
	let t10 = live & !t7;
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
		let t13 = splat(4u32);
		let t14 = x1 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t12 + cat_w(t15, Z2);
		let t17 = lda_u32(t16, t9);
		let t18 = if004424d72d4c55c(l, lid0, t9, x0b, x0i, t17);
		t8 = bsl_w(t9, t18, t8);
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
		let t21: R<4>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x1);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[8 + j] = (t28 >> 32) as u32;
			}
			t21 = regs4(t25);
		} else {
			t21 = i4cd05dd80ba711de(l, lid0, t10, t20, x1);
		}
		t8 = bsl_w(t10, t21, t8);
	}
	res = t8;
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

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn icab973a16a05887d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = iabd5a0bc9ead4702(l, lid0, live, x0, &mut (*x1), x3);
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
		let t5 = idd73c8e29e5c3775(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = iba19b19f5dfeb818(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i2ca07a5431f8c70b(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo(t15);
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
				let t36 = cat_w(t34, Z2) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo(t37);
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
				let t41 = i2b0b5a475ca1e1d8(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_agg`.
pub(super) unsafe fn icad5c75fcb5f9a53(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 14];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x6 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x6, live);
	x7 = i52a52a764aff6ca5(l, lid0, live, x6, x4, 34u32);
	x8 = i52a52a764aff6ca5(l, lid0, live, x6, x4, 36u32);
	let t6 = splat(4294967295u32);
	let t7 = cne_r(x8, t6);
	let t8 = live & t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10: R<2>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words4(x6);
			let t13 = words2(x8);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t10 = regs2(t14);
		} else {
			t10 = icd83627117990083(l, lid0, t8, x6, x8);
		}
		let t17 = splat(35u32);
		let t18 = ceq_r(t10, t17);
		t9 = bsl_r(t8, t18, t9);
	}
	x9 = t9;
	let mut t19 = Z2;
	let t20 = live & x9;
	let t21 = live & !x9;
	{
		t19 = bsl_r(t20, x8, t19);
	}
	{
		t19 = bsl_r(t21, x7, t19);
	}
	x10 = t19;
	let mut t22 = Z2;
	let t23 = live & x9;
	let t24 = live & !x9;
	{
		t22 = bsl_r(t23, x7, t22);
	}
	{
		t22 = bsl_r(t24, x8, t22);
	}
	x11 = t22;
	let t25 = ceq_r(x11, t6);
	let t26 = live & t25;
	if any(&t26) {
		let mut t27 = t26;
		loop {
			(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t27, x4, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
			let t28 = splat(12u32);
			res = bsl_r(t27, t28, res);
			live = live & !t27;
			t27 = t27 & live;
			if any(&t27) {
				let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t27 = t27 & t29;
			}
			if !any(&t27) { break; }
		}
	}
	if any(&live) {
		let t30: R<2>;
		let t31 = bits(&live);
		if t31.count_ones() <= 2 {
			let t32 = words4(x6);
			let t33 = words2(x10);
			let mut t34 = [0u32; 8];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], 41u32);
				t34[j] = vgetq_lane_u32::<0>(t36[0]);
			}
			t30 = regs2(t34);
		} else {
			t30 = i52a52a764aff6ca5(l, lid0, live, x6, x10, 41u32);
		}
		let t37 = cne_r(t30, t6);
		let t38 = live & !t37;
		let mut t39: R<2> = t37;
		if any(&t38) {
			let t40: R<2>;
			let t41 = bits(&t38);
			if t41.count_ones() <= 2 {
				let t42 = words4(x6);
				let t43 = words2(x10);
				let mut t44 = [0u32; 8];
				let mut t45 = t41;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 42u32);
					t44[j] = vgetq_lane_u32::<0>(t46[0]);
				}
				t40 = regs2(t44);
			} else {
				t40 = i52a52a764aff6ca5(l, lid0, t38, x6, x10, 42u32);
			}
			let t47 = cne_r(t40, t6);
			t39 = bsl_r(t38, t47, t39);
		}
		let t48 = live & t39;
		if any(&t48) {
			let mut t49 = t48;
			loop {
				(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t49, x10, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
				let t50 = splat(21u32);
				res = bsl_r(t49, t50, res);
				live = live & !t49;
				t49 = t49 & live;
				if any(&t49) {
					let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t49 = t49 & t51;
				}
				if !any(&t49) { break; }
			}
		}
		if any(&live) {
			let t52: R<2>;
			let t53 = bits(&live);
			if t53.count_ones() <= 2 {
				let t54 = words4(x6);
				let t55 = words2(x10);
				let mut t56 = [0u32; 8];
				let mut t57 = t53;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], 35u32);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t52 = regs2(t56);
			} else {
				t52 = i52a52a764aff6ca5(l, lid0, live, x6, x10, 35u32);
			}
			x12 = t52;
			let t59 = ix_on(live, t0);
			let t60 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t59, 288);
			let t61 = sx64(x3);
			let t62 = ix_on(live, t0);
			let t63 = ld_u64(x0b.wrapping_add(248u64 as usize) as *const u8, t62, 288);
			let t64 = ceq_r(x12, t6);
			let mut t65 = Z4;
			let t66 = live & t64;
			let t67 = live & !t64;
			if any(&t66) {
				let t68 = ix_on(t66, t0);
				let t69 = ld_u64(x0b.wrapping_add(256u64 as usize) as *const u8, t68, 288);
				t65 = bsl_w(t66, t69, t65);
			}
			if any(&t67) {
				let t70: R<4>;
				let t71 = bits(&t67);
				if t71.count_ones() <= 2 {
					let t72 = words2(x12);
					let mut t73 = [0u32; 16];
					let mut t74 = t71;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t72[j]);
						let t76: u64 = t75 as u64;
						t73[j] = t76 as u32;
						t73[8 + j] = (t76 >> 32) as u32;
					}
					t70 = regs4(t73);
				} else {
					let t77: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
					let t78: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
					let t79 = cat_w(lo(t77), lo(t78));
					let t80 = splat64(x0b as usize as u64) + t79;
					let t81 = cat_w(lo(t80), hi(t80));
					t70 = i1191676f798a88c6(l, lid0, t67, t81, x12);
				}
				t65 = bsl_w(t67, t70, t65);
			}
			let t82 = cat_w(lo(x2), Z2);
			let t83 = splat64(((-1i32) as i64) as u64);
			i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, t60, t82, t61, t83, t63, t65);
			let t84: R<2>;
			let t85 = bits(&live);
			if t85.count_ones() <= 2 {
				let t86 = words4(x6);
				let t87 = words2(x10);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], 11u32);
					t88[j] = vgetq_lane_u32::<0>(t90[0]);
				}
				t84 = regs2(t88);
			} else {
				t84 = i52a52a764aff6ca5(l, lid0, live, x6, x10, 11u32);
			}
			x13 = t84;
			let t91 = cne_r(x13, t6);
			let t92 = live & t91;
			if any(&t92) {
				let t93 = ix_on(t92, t0);
				let t94 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t93, 288);
				let t95 = sx64(x3);
				let t96 = cat_w(lo(x2), Z2);
				let t97 = splat64(((-1i32) as i64) as u64);
				let t98 = splat64(0i64 as u64);
				let t99 = cat_w(lo(x13), Z2);
				i291dc1c62342b9aa(l, lid0, t92, x1b, x1i, 2u32, t94, t96, t95, t97, t98, t99);
				let mut t100 = t92;
				loop {
					x14 = i0575b8974204a40c(l, lid0, t100, x0b, x0i, x1b, x1i, x13, &mut (*x5));
					let t101 = cne_r(x14, t6);
					let t102 = t100 & t101;
					{
						res = bsl_r(t102, x14, res);
						live = live & !t102;
					}
					t100 = t100 & live;
					if any(&t100) {
						let t103 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t100 = t100 & t103;
					}
					if !any(&t100) { break; }
				}
			}
			if any(&live) {
				let t104 = ix_on(live, t0);
				let t105 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t104, 288);
				let t106 = sx64(x3);
				let t107 = cat_w(lo(x2), Z2);
				let t108 = splat64(((-1i32) as i64) as u64);
				let t109 = splat64(((-1i32) as i64) as u64);
				let t110 = cat_w(lo(x11), Z2);
				i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 2u32, t105, t107, t106, t108, t109, t110);
				let mut t111 = live;
				loop {
					x15 = i0575b8974204a40c(l, lid0, t111, x0b, x0i, x1b, x1i, x11, &mut (*x5));
					let t112 = cne_r(x15, t6);
					let t113 = t111 & t112;
					{
						res = bsl_r(t113, x15, res);
						live = live & !t113;
					}
					t111 = t111 & live;
					if any(&t111) {
						let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t111 = t111 & t114;
					}
					if !any(&t111) { break; }
				}
				if any(&live) {
					let t115: R<2>;
					let t116 = bits(&live);
					if t116.count_ones() <= 2 {
						let t117 = words4(x6);
						let t118 = words2(x10);
						let mut t119 = [0u32; 8];
						let mut t120 = t116;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 27u32);
							t119[j] = vgetq_lane_u32::<0>(t121[0]);
						}
						t115 = regs2(t119);
					} else {
						t115 = i52a52a764aff6ca5(l, lid0, live, x6, x10, 27u32);
					}
					x16 = t115;
					let t122 = ceq_r(x16, t6);
					let t123 = live & t122;
					if any(&t123) {
						let mut t124 = t123;
						loop {
							(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t124, x10, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
							let t125 = splat(22u32);
							res = bsl_r(t124, t125, res);
							live = live & !t124;
							t124 = t124 & live;
							if any(&t124) {
								let t126 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t124 = t124 & t126;
							}
							if !any(&t124) { break; }
						}
					}
					if any(&live) {
						let t127: R<2>;
						let t128 = bits(&live);
						if t128.count_ones() <= 2 {
							let t129 = words4(x6);
							let t130 = words2(x16);
							let mut t131 = [0u32; 8];
							let mut t132 = t128;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t129[8 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j]);
								t131[j] = vgetq_lane_u32::<0>(t133[0]);
							}
							t127 = regs2(t131);
						} else {
							t127 = icd83627117990083(l, lid0, live, x6, x16);
						}
						let t134 = splat(23u32);
						let t135 = cne_r(t127, t134);
						let t136 = live & t135;
						if any(&t136) {
							let mut t137 = t136;
							loop {
								(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t137, x16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
								let t138 = splat(8u32);
								res = bsl_r(t137, t138, res);
								live = live & !t137;
								t137 = t137 & live;
								if any(&t137) {
									let t139 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t137 = t137 & t139;
								}
								if !any(&t137) { break; }
							}
						}
						if any(&live) {
							x17 = splat(0i32 as u32);
							let t140: R<2>;
							let t141 = bits(&live);
							if t141.count_ones() <= 2 {
								let t142 = words4(x6);
								let t143 = words2(x16);
								let mut t144 = [0u32; 8];
								let mut t145 = t141;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), ((t142[8 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8, t143[j]);
									t144[j] = vgetq_lane_u32::<0>(t146[0]);
								}
								t140 = regs2(t144);
							} else {
								t140 = iea4eee967b6b08c6(l, lid0, live, x6, x16);
							}
							x18 = t140;
							let mut t147 = live;
							loop {
								let t148 = cne_r(x18, t6);
								t147 = t147 & t148;
								if !any(&t147) { break; }
								let mut t149 = Z2;
								let t150: R<2>;
								let t151 = bits(&t147);
								if t151.count_ones() <= 2 {
									let t152 = words4(x6);
									let t153 = words2(x18);
									let mut t154 = [0u32; 8];
									let mut t155 = t151;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										let t156 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, t153[j]);
										t154[j] = vgetq_lane_u32::<0>(t156[0]);
									}
									t150 = regs2(t154);
								} else {
									t150 = i2ec516cdbf5d05e8(l, lid0, t147, x6, x18);
								}
								let t157 = !t150;
								let t158 = t147 & t157;
								if any(&t158) {
									t149 = t149 | t158;
								}
								let t159: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t147[r], live[r]), t149[r])));
								if any(&t159) {
									let mut t160 = t159;
									loop {
										x20 = ib5b9a0cb4b629e5a(l, lid0, t160, x0b, x0i, x1b, x1i, x2, x3, x17, x18, &mut x19, &mut (*x5));
										let t161 = cne_r(x20, t6);
										let t162 = t160 & t161;
										{
											res = bsl_r(t162, x20, res);
											live = live & !t162;
										}
										t160 = t160 & live;
										if any(&t160) {
											let t163 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t160 = t160 & t163;
										}
										if !any(&t160) { break; }
									}
									let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t159[r], live[r]), t149[r])));
									if any(&t164) {
										let t165 = cne_r(x19, t6);
										let t166 = t164 & t165;
										if any(&t166) {
											let mut t167 = t166;
											loop {
												(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t167, x18, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
												let t168 = splat(19u32);
												res = bsl_r(t167, t168, res);
												live = live & !t167;
												t167 = t167 & live;
												if any(&t167) {
													let t169 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t167 = t167 & t169;
												}
												if !any(&t167) { break; }
											}
										}
										let t170: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t164[r], live[r]), t149[r])));
										if any(&t170) {
											let t171 = x17;
											x17 = x17 - t170;
										}
									}
								}
								let t172 = t147 & live;
								let t173: R<2>;
								let t174 = bits(&t172);
								if t174.count_ones() <= 2 {
									let t175 = words4(x6);
									let t176 = words2(x16);
									let t177 = words2(x18);
									let mut t178 = [0u32; 8];
									let mut t179 = t174;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										let t180 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8, t176[j], t177[j]);
										t178[j] = vgetq_lane_u32::<0>(t180[0]);
									}
									t173 = regs2(t178);
								} else {
									t173 = i2ee9ccd76df894b7(l, lid0, t172, x6, x16, x18);
								}
								x18 = bsl_r(t172, t173, x18);
								t147 = t147 & live;
							}
							if any(&live) {
								res = bsl_r(live, t6, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `wv_pcol`.
pub(super) unsafe fn icadaa54a69ffa514(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t1, 120);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		res = bsl_r(t5, t3, res);
		live = live & !t5;
	}
	if any(&live) {
		x2 = 0u32;
		let mut t6 = live;
		loop {
			let t7 = ix_on(t6, t0);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
			let t9 = ix_on(t6, t0);
			let t10 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t9, 120);
			let t11: R<2>;
			let t12 = bits(&t6);
			if t12.count_ones() <= 2 {
				let t13 = words4(t8);
				let t14 = words2(t10);
				let mut t15 = [0u32; 8];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j]);
					t15[j] = t17;
				}
				t11 = regs2(t15);
			} else {
				t11 = icbe997ebadc373c4(l, lid0, t6, t8, t10);
			}
			let t18 = splat(x2);
			let t19 = clt_r(t18, t11);
			t6 = t6 & t19;
			if !any(&t6) { break; }
			let t20 = ix_on(t6, t0);
			let t21 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t20, 120);
			let t22: R<2>;
			let t23 = bits(&t6);
			if t23.count_ones() <= 2 {
				let t24 = words2(t21);
				let mut t25 = [0u32; 8];
				let mut t26 = t23;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i810d499c41928af9(l, lid0, splat(u32::MAX), t24[j], x2);
					t25[j] = t27;
				}
				t22 = regs2(t25);
			} else {
				let t28 = splat(x2);
				t22 = ia1359a0fdae0f49b(l, lid0, t6, t21, t28);
			}
			x3 = t22;
			let t29 = ix_on(t6, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 120);
			let t31 = splat(4u32);
			let t32 = x3 + t31;
			let t33: R<2> = lo(t32);
			let t34 = t30 + cat_w(t33, Z2);
			x4 = lda_u32(t34, t6);
			let t35 = ix_on(t6, t0);
			let t36 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t35, 120);
			let t37: R<2> = lo(x3);
			let t38 = t36 + cat_w(t37, Z2);
			let t39 = lda_u32(t38, t6);
			let t40 = splat(2u32);
			let t41 = ceq_r(t39, t40);
			let t42 = splat(255u32);
			let t43 = x4 & t42;
			let t44 = ix_on(t6, t0);
			let t45 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t44, 120);
			let t46 = ceq_r(t43, t45);
			let t47 = t41 & t46;
			let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t49 = t48 & t42;
			let t50 = splat(x1);
			let t51 = ceq_r(t49, t50);
			let t52 = t47 & t51;
			let t53 = t6 & t52;
			{
				let t54 = splat(x2);
				res = bsl_r(t53, t54, res);
				live = live & !t53;
			}
			let t55 = t6 & live;
			let t56 = x2;
			x2 = x2.wrapping_add(1u32);
			t6 = t6 & live;
		}
		if any(&live) {
			res = bsl_r(live, t3, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_t_mask`.
pub(super) unsafe fn icaf6156530ff21ea(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<2> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `wave_retract_scan_items_n`.
#[inline]
pub(super) unsafe fn icafd5679984919d8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_atomic_load`.
#[inline]
pub(super) unsafe fn icb00ca30815f117c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0 as *const u32).read_unaligned();
	return res;
}

/// `intern_made_scan_items_n`.
#[inline]
pub(super) unsafe fn icb1ec1eda8131f9b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_header_inner`.
pub(super) unsafe fn icb44668df4c1d8db(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(8usize), 1u32);
	}
}

/// `sk_label_grow`.
pub(super) unsafe fn icb9bd5c53a915464(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = 2u32.wrapping_mul(((x0.wrapping_add(56usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) <= x1;
	if !t0 {
		t0 = x1 >= 2048u32;
	}
	if t0 {
		return;
	}
	x2 = 0u32;
	loop {
		if !(x2 < x1) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			x4 = (x0.wrapping_add(18768usize).wrapping_add((x2 as u64).wrapping_mul(16u64) as usize).wrapping_add((x3 as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4 as u32);
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4.wrapping_shr(32u64 as u32) as u32);
			let t1 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(2u32.wrapping_mul(x1) as u64);
	x5 = 0u32;
	loop {
		if !(x5 < 2u32.wrapping_mul(x1)) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	x6 = 0u32;
	't4: loop {
		if !(x6 < x1) { break; }
		't5: {
			x7 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			x8 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			if ((x7) == (-1i64)) {
				break 't5;
			}
			x9 = if1e07663626b592f(l, lid0, live, x0, x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x8);
			let t6 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
			(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
		}
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `st_arity`.
pub(super) unsafe fn icbe997ebadc373c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_reads_none`.
#[inline]
pub(super) unsafe fn icbed154f2bface7a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i2d811dd0d40d6ed8(l, lid0, live, x0, 26u32);
	let mut t1: bool = x1 == t0;
	if !t1 {
		let t2 = i2d811dd0d40d6ed8(l, lid0, live, x0, 27u32);
		t1 = x1 == t2;
	}
	res = t1;
	return res;
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn icc0936314fd6ce59(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z4; 6];
	let mut live = k;
	let mut res = Z4;
	x4 = 0u32;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `wv_match_bound`.
pub(super) unsafe fn icc35528061379caa(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = iab37585f4d2a8a50(l, lid0, x0, x1, x2, x3, x4, x5);
	x7 = lo(x6);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = lo(t0);
	x9 = Z2;
	let t1 = splat(1u32);
	let t2 = ceq_r(x8, t1);
	{
		res = bsl_r(t2, t1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(3u32);
		let t4 = ceq_r(x8, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i3564456b4c7d24f6(l, lid0, splat(u32::MAX), x1);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i3564456b4c7d24f6(l, lid0, t5, x1);
				t6 = splat(t11);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13 = ceq_r(x8, t12);
			let t14 = live & t13;
			{
				let t15: R<2>;
				let t16 = bits(&t14);
				if t16.count_ones() <= 2 {
					let t17 = words2(x7);
					let mut t18 = [0u32; 8];
					let mut t19 = t16;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), x1, t17[j]);
						t18[j] = vgetq_lane_u32::<0>(t20[0]);
					}
					t15 = regs2(t18);
				} else {
					let t21 = splat64(x1 as usize as u64);
					t15 = iea4eee967b6b08c6(l, lid0, t14, t21, x7);
				}
				x10 = t15;
				let mut t22 = t14;
				loop {
					let t23 = splat(4294967295u32);
					let t24 = cne_r(x10, t23);
					t22 = t22 & t24;
					if !any(&t22) { break; }
					let t25 = x9;
					x9 = x9 - t22;
					let t26 = t22 & live;
					let t27: R<2>;
					let t28 = bits(&t26);
					if t28.count_ones() <= 2 {
						let t29 = words2(x7);
						let t30 = words2(x10);
						let mut t31 = [0u32; 8];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), x1, t29[j], t30[j]);
							t31[j] = vgetq_lane_u32::<0>(t33[0]);
						}
						t27 = regs2(t31);
					} else {
						let t34 = splat64(x1 as usize as u64);
						t27 = i2ee9ccd76df894b7(l, lid0, t26, t34, x7, x10);
					}
					x10 = t27;
				}
			}
			res = bsl_r(live, x9, res);
			live = live & !live;
		}
	}
	res
}

/// `state_end`.
pub(super) unsafe fn icc4964c5f18c2c5d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z2;
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = bsl_r(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `wv_levelled`.
#[inline]
pub(super) unsafe fn icc4d9245d95b658a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `pl_fold`.
pub(super) unsafe fn icc5b27ffe75ca06e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z2; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z4; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(1704u32))));
	let t0: R<2>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8 = x5 + t7;
	let t9 = Z2;
	let t10 = words2(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12 = x6 + t11;
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15 = x6 + t14;
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18 = x6 + t17;
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21 = x6 + t20;
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23 = ceq_r(x8, t9);
	let t24 = splat(5u32);
	let t25 = ceq_r(x8, t24);
	let t26 = t23 | t25;
	let t27 = splat(6u32);
	let t28 = ceq_r(x8, t27);
	let t29 = t26 | t28;
	let t30 = t20 * x9;
	let t31 = splat(2560u32);
	let t32 = t31 + t30;
	let t33 = splat(12u32);
	let t34 = t32 + t33;
	let t35 = ix_on(live, t34);
	let t36 = ld_u32(x1 as *const u8, t35, 1);
	let t37 = cne_r(t36, t9);
	let t38 = t29 | t37;
	let t39 = live & t38;
	{
		live = live & !t39;
	}
	if any(&live) {
		let t40 = iota(x4);
		let t41 = i17f20183937eb8dd(l, lid0, live, x0, x1, x2, x3, t40, x6);
		let t42 = iota(0u32);
		let t43 = ix_on(live, t42);
		let t44 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t43, 128);
		let t45 = ceq_r(t44, t9);
		let t46 = live & t45;
		{
			live = live & !t46;
		}
		if any(&live) {
			let t47 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t47, splat64(0u64));
			x13 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t48 = splat(48u32);
			x15 = x6 + t48;
			x16 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x16);
				let t51 = clt_r(t50, x10);
				let t52 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t53 = t51 & t52;
				t49 = t49 & t53;
				if !any(&t49) { break; }
				let t54: R<4>;
				let t55 = bits(&t49);
				if t55.count_ones() <= 2 {
					let t56 = words2(x5);
					let mut t57 = [0u32; 16];
					let mut t58 = t55;
					while t58 != 0 {
						let j = t58.trailing_zeros() as usize;
						t58 &= t58 - 1;
						let t59 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t56[j], x16);
						let t60: u64 = t59;
						t57[j] = t60 as u32;
						t57[8 + j] = (t60 >> 32) as u32;
					}
					t54 = regs4(t57);
				} else {
					t54 = i400d7b5e9d4f446f(l, lid0, t49, x3, x5, x16);
				}
				x17 = t54;
				let t61 = splat(680u32);
				let t62 = x5 + t61;
				let t63 = splat(4u32.wrapping_mul(x16));
				let t64 = t62 + t63;
				let t65 = ix_on(t49, t64);
				let t66 = ld_u32(x3 as *const u8, t65, 1);
				x18 = cat_w(lo(t66), Z2);
				let t67 = lt64(splat64(0u64), x17);
				let t68 = t49 & t67;
				if any(&t68) {
					let t69 = x17 + x18;
					let t70: R<4>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let t72 = words4(x14);
						let t73 = words4(t69);
						let mut t74 = [0u32; 16];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64, (t73[8 + j] as u64) << 32 | t73[j] as u64);
							let t77: u64 = t76;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t70 = regs4(t74);
					} else {
						t70 = i439aef31cc1a78b9(l, lid0, t68, x14, t69);
					}
					x14 = bsl_w(t68, t70, x14);
					let t78 = x15 + t11;
					let t79 = ix_on(t68, t78);
					let t80 = ld_u32(x1 as *const u8, t79, 1);
					x19 = sx64(t80);
					let t81 = x15 + t14;
					let t82 = ix_on(t68, t81);
					let t83 = ld_u32(x1 as *const u8, t82, 1);
					x20 = sx64(t83);
					let t84 = splat(4294967295u32);
					x21 = t84;
					x22 = 0u32;
					let mut t85 = t68;
					loop {
						let t86 = ix_on(t85, t42);
						let t87 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t86, 128);
						let t88 = splat(x22);
						let t89 = clt_r(t88, t87);
						let t90 = ceq_r(x21, t84);
						let t91 = t89 & t90;
						t85 = t85 & t91;
						if !any(&t85) { break; }
						let t92 = splat64(x1 as usize as u64);
						let t93 = splat(x22);
						let t94 = i9e51a5d49d9a1b7e(l, lid0, t85, x0, t92, (t41.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t93);
						let t95 = splat64(x1 as usize as u64);
						let t96 = (t41.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						i808c742637b2f003(l, lid0, t85, x0, t95, t96, 0u32, t94, &mut x23, &mut x24);
						let t97 = eq64(x23, x19);
						let t98 = eq64(x24, x20);
						let t99 = t97 & t98;
						let t100 = t85 & t99;
						{
							let t101 = splat(x22);
							x21 = bsl_r(t100, t101, x21);
						}
						let t102 = t85 & live;
						let t103 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t104 = cne_r(x21, t84);
					let t105 = t68 & t104;
					if any(&t105) {
						let t106: R<4>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = words2(x5);
							let mut t109 = [0u32; 16];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t108[j], x16.wrapping_add(1u32));
								let t112: u64 = t111;
								t109[j] = t112 as u32;
								t109[8 + j] = (t112 >> 32) as u32;
							}
							t106 = regs4(t109);
						} else {
							t106 = i400d7b5e9d4f446f(l, lid0, t105, x3, x5, x16.wrapping_add(1u32));
						}
						let t113: R<4>;
						let t114 = bits(&t105);
						if t114.count_ones() <= 2 {
							let t115 = words4(t106);
							let mut t116 = [0u32; 16];
							let mut t117 = t114;
							while t117 != 0 {
								let j = t117.trailing_zeros() as usize;
								t117 &= t117 - 1;
								let t118 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t115[8 + j] as u64) << 32 | t115[j] as u64, 65536u64);
								let t119: u64 = t118;
								t116[j] = t119 as u32;
								t116[8 + j] = (t119 >> 32) as u32;
							}
							t113 = regs4(t116);
						} else {
							let t120 = splat64(65536u64);
							t113 = ifa48334e9f5ddb03(l, lid0, t105, t106, t120);
						}
						let (mut t121xl, mut t121xh, mut t121yl, mut t121yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t121xl.as_mut_ptr().add(0), t113[0]); vst1q_u32(t121xh.as_mut_ptr().add(0), t113[2]); vst1q_u32(t121yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t121yh.as_mut_ptr().add(0), x17[2]);
						vst1q_u32(t121xl.as_mut_ptr().add(4), t113[1]); vst1q_u32(t121xh.as_mut_ptr().add(4), t113[3]); vst1q_u32(t121yl.as_mut_ptr().add(4), x17[1]); vst1q_u32(t121yh.as_mut_ptr().add(4), x17[3]);
						for j in 0..8 { let q = (((t121xh[j] as u64) << 32 | t121xl[j] as u64) as u64).checked_div(((t121yh[j] as u64) << 32 | t121yl[j] as u64) as u64).unwrap_or(0) as u64; t121xl[j] = q as u32; t121xh[j] = (q >> 32) as u32; }
						let t122: R<2> = R([vld1q_u32(t121xl.as_ptr().add(0)), vld1q_u32(t121xl.as_ptr().add(4))]);
						let t123: R<2> = R([vld1q_u32(t121xh.as_ptr().add(0)), vld1q_u32(t121xh.as_ptr().add(4))]);
						let t124 = cat_w(t122, t123);
						let t125 = splat(936u32);
						let t126 = x5 + t125;
						let t127 = splat(8u32);
						let t128 = t127 * x21;
						let t129 = t126 + t128;
						let t130 = words2(t129);
						stj_u64(t105, t124, |j| (x3 as *mut u8).add(t130[j] as usize * 1));
						let t131 = splat(28u32);
						let t132 = x15 + t131;
						let t133 = ix_on(t105, t132);
						let t134 = ld_u32(x1 as *const u8, t133, 1);
						let t135 = x15 + t33;
						let t136 = ix_on(t105, t135);
						let t137 = ld_u32(x1 as *const u8, t136, 1);
						let t138 = splat(234881024u32);
						let t139 = t137 & t138;
						let t140 = cne_r(t139, t9);
						let mut t141 = Z2;
						let t142 = t105 & t140;
						let t143 = t105 & !t140;
						{
							let t144 = splat(2147483648u32);
							t141 = bsl_r(t142, t144, t141);
						}
						{
							t141 = bsl_r(t143, t9, t141);
						}
						let t145 = t134 | t141;
						let t146 = splat(1448u32);
						let t147 = x5 + t146;
						let t148 = splat(4u32);
						let t149 = t148 * x21;
						let t150 = t147 + t149;
						let t151 = words2(t150);
						stj_u32(t105, t145, |j| (x3 as *mut u8).add(t151[j] as usize * 1));
					}
				}
				let t152 = splat(8u32);
				let t153 = x15 + t152;
				let t154 = ix_on(t49, t153);
				let t155 = ld_u32(x1 as *const u8, t154, 1);
				let t156 = splat(4u32);
				let t157 = t156 * t155;
				let t158 = t152 + t157;
				let t159 = t156 * t158;
				x15 = x15 + t159;
				let t160 = t49 & live;
				let t161 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t162 = live;
			loop {
				let t163 = splat(1u32);
				let t164 = x10 + t163;
				let t165 = splat(x25);
				let t166 = clt_r(t165, t164);
				let t167 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t168 = t166 & t167;
				t162 = t162 & t168;
				if !any(&t162) { break; }
				let t169 = splat(424u32);
				let t170 = x5 + t169;
				let t171 = splat(4u32.wrapping_mul(x25));
				let t172 = t170 + t171;
				let t173 = words2(t172);
				stj_u32(t162, t9, |j| (x3 as *mut u8).add(t173[j] as usize * 1));
				let t174 = splat(680u32);
				let t175 = x5 + t174;
				let t176 = splat(4u32.wrapping_mul(x25));
				let t177 = t175 + t176;
				let t178 = words2(t177);
				stj_u32(t162, t9, |j| (x3 as *mut u8).add(t178[j] as usize * 1));
				let t179 = t162 & live;
				let t180 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t181 = live & x12;
			{
				let t182: R<2> = lo(x13);
				let t183 = splat(420u32);
				let t184 = x5 + t183;
				let t185 = words2(t184);
				stj_u32(t181, t182, |j| (x3 as *mut u8).add(t185[j] as usize * 1));
				let t186 = splat(408u32);
				let t187 = x5 + t186;
				let t188 = words2(t187);
				stj_u64(t181, x14, |j| (x3 as *mut u8).add(t188[j] as usize * 1));
			}
			let t189 = x5 + t11;
			let t190 = ix_on(live, t189);
			x26 = ld_u32(x3 as *const u8, t190, 1);
			x27 = t9;
			let t191 = ceq_r(x26, t9);
			let t192 = live & t191;
			if any(&t192) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t193 = splat(4294967295u32);
				let t194 = cne_r(x7, t193);
				let t195 = t192 & t194;
				if any(&t195) {
					let t196 = t41.as_ptr() as *const u8;
					let t197 = i8f9abf0ac22623ff(l, lid0, t195, x0, t196, 0u32, x7, &mut x29, &mut x30);
					let t198 = cne_r(t197, t193);
					let t199 = cne_r(x30, t193);
					let t200 = t198 & t199;
					let t201 = cne_r(x30, x29);
					let t202 = t200 & t201;
					x28 = bsl_r(t195, t202, x28);
				}
				x31 = 0u32;
				let mut t203 = t192;
				loop {
					let t204 = ix_on(t203, t42);
					let t205 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t204, 128);
					let t206 = splat(x31);
					let t207 = clt_r(t206, t205);
					let t208 = !x28;
					let t209 = t207 & t208;
					t203 = t203 & t209;
					if !any(&t203) { break; }
					let t210 = splat(x31);
					let t211 = cne_r(t210, x7);
					let t212 = t203 & t211;
					let mut t213: R<2> = t211;
					if any(&t212) {
						let t214 = splat(x31);
						let t215 = i60f1dc78cb417d69(l, lid0, t212, x0, t41.as_ptr() as *const u8, 0u32, t214);
						t213 = bsl_r(t212, t215, t213);
					}
					let t216 = t203 & t213;
					let mut t217: R<2> = t213;
					if any(&t216) {
						let t218 = ide8779417ce3233d(l, lid0, t216, x0, t41.as_ptr() as *const u8, 0u32, x31);
						let t219 = lt64(splat64(0u64), t218);
						t217 = bsl_r(t216, t219, t217);
					}
					x28 = bsl_r(t203, t217, x28);
					let t220 = t203 & live;
					let t221 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t222 = t192 & x28;
				{
					let t223 = splat(1u32);
					x27 = bsl_r(t222, t223, x27);
				}
			}
			let t224 = live & !t191;
			if any(&t224) {
				let t225 = splat(4u32);
				let t226 = cne_r(x26, t225);
				let t227 = t224 & t226;
				if any(&t227) {
					let t228 = splat(408u32);
					let t229 = x5 + t228;
					let t230 = ix_on(t227, t229);
					x32 = ld_u64(x3 as *const u8, t230, 1);
					let t231 = x5 + t9;
					let t232 = ix_on(t227, t231);
					x33 = ld_u64(x3 as *const u8, t232, 1);
					let t233 = splat(420u32);
					let t234 = x5 + t233;
					let t235 = ix_on(t227, t234);
					let t236 = ld_u32(x3 as *const u8, t235, 1);
					x34 = cat_w(lo(t236), Z2);
					let t237 = lt64(splat64(1u64), x34);
					let mut t238 = Z4;
					let t239 = t227 & t237;
					let t240 = t227 & !t237;
					{
						t238 = bsl_w(t239, x34, t238);
					}
					{
						let t241 = splat64(1u64);
						t238 = bsl_w(t240, t241, t238);
					}
					let t242: R<4>;
					let t243 = bits(&t227);
					if t243.count_ones() <= 2 {
						let t244 = words4(x33);
						let t245 = words4(t238);
						let mut t246 = [0u32; 16];
						let mut t247 = t243;
						while t247 != 0 {
							let j = t247.trailing_zeros() as usize;
							t247 &= t247 - 1;
							let t248 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t244[8 + j] as u64) << 32 | t244[j] as u64, (t245[8 + j] as u64) << 32 | t245[j] as u64);
							let t249: u64 = t248;
							t246[j] = t249 as u32;
							t246[8 + j] = (t249 >> 32) as u32;
						}
						t242 = regs4(t246);
					} else {
						t242 = ifa48334e9f5ddb03(l, lid0, t227, x33, t238);
					}
					x35 = t242;
					let t250 = lt64(splat64(1u64), x32);
					let mut t251 = Z4;
					let t252 = t227 & t250;
					let t253 = t227 & !t250;
					{
						t251 = bsl_w(t252, x32, t251);
					}
					{
						let t254 = splat64(1u64);
						t251 = bsl_w(t253, t254, t251);
					}
					x36 = t251;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t255 = t227;
					loop {
						let t256 = ix_on(t255, t42);
						let t257 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t256, 128);
						let t258 = splat(x38);
						let t259 = clt_r(t258, t257);
						t255 = t255 & t259;
						if !any(&t255) { break; }
						let mut t260 = Z2;
						let t261 = splat(x38);
						let t262 = i60f1dc78cb417d69(l, lid0, t255, x0, t41.as_ptr() as *const u8, 0u32, t261);
						let t263 = !t262;
						let t264 = t255 & t263;
						if any(&t264) {
							t260 = t260 | t264;
						}
						let t265: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t255[r], live[r]), t260[r])));
						if any(&t265) {
							let t266 = splat(152u32);
							let t267 = x5 + t266;
							let t268 = splat(4u32.wrapping_mul(x38));
							let t269 = t267 + t268;
							let t270 = ix_on(t265, t269);
							let t271 = ld_u32(x3 as *const u8, t270, 1);
							x39 = cat_w(lo(t271), Z2);
							x40 = ide8779417ce3233d(l, lid0, t265, x0, t41.as_ptr() as *const u8, 0u32, x38);
							let t272 = lt64(splat64(0u64), x39);
							let t273 = lt64(x39, x40);
							let t274 = t272 & t273;
							let t275 = t265 & t274;
							{
								let t276: R<4>;
								let t277 = bits(&t275);
								if t277.count_ones() <= 2 {
									let t278 = words4(x36);
									let t279 = words4(x40);
									let mut t280 = [0u32; 16];
									let mut t281 = t277;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t278[8 + j] as u64) << 32 | t278[j] as u64, (t279[8 + j] as u64) << 32 | t279[j] as u64);
										let t283: u64 = t282;
										t280[j] = t283 as u32;
										t280[8 + j] = (t283 >> 32) as u32;
									}
									t276 = regs4(t280);
								} else {
									t276 = ifa48334e9f5ddb03(l, lid0, t275, x36, x40);
								}
								let (mut t284xl, mut t284xh, mut t284yl, mut t284yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t284xl.as_mut_ptr().add(0), t276[0]); vst1q_u32(t284xh.as_mut_ptr().add(0), t276[2]); vst1q_u32(t284yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t284yh.as_mut_ptr().add(0), x39[2]);
								vst1q_u32(t284xl.as_mut_ptr().add(4), t276[1]); vst1q_u32(t284xh.as_mut_ptr().add(4), t276[3]); vst1q_u32(t284yl.as_mut_ptr().add(4), x39[1]); vst1q_u32(t284yh.as_mut_ptr().add(4), x39[3]);
								for j in 0..8 { let q = (((t284xh[j] as u64) << 32 | t284xl[j] as u64) as u64).checked_div(((t284yh[j] as u64) << 32 | t284yl[j] as u64) as u64).unwrap_or(0) as u64; t284xl[j] = q as u32; t284xh[j] = (q >> 32) as u32; }
								let t285: R<2> = R([vld1q_u32(t284xl.as_ptr().add(0)), vld1q_u32(t284xl.as_ptr().add(4))]);
								let t286: R<2> = R([vld1q_u32(t284xh.as_ptr().add(0)), vld1q_u32(t284xh.as_ptr().add(4))]);
								let t287 = cat_w(t285, t286);
								x36 = bsl_w(t275, t287, x36);
							}
							let t288 = eq64(x32, splat64(0u64));
							let t289 = splat(88u32);
							let t290 = x5 + t289;
							let t291 = splat(x38);
							let t292 = t290 + t291;
							let t293 = ix_on(t265, t292);
							let t294 = ld_u8(x3 as *const u8, t293, 1);
							let t295 = cne_r(t294, t9);
							let t296 = t288 & t295;
							let t297 = lt64(splat64(1u64), x39);
							let mut t298 = Z4;
							let t299 = t265 & t297;
							let t300 = t265 & !t297;
							{
								t298 = bsl_w(t299, x39, t298);
							}
							{
								let t301 = splat64(1u64);
								t298 = bsl_w(t300, t301, t298);
							}
							let t302 = splat64(2u64) * t298;
							let t303 = ge64(x40, t302);
							let t304 = t296 & t303;
							let t305 = t265 & t304;
							{
								let t306 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = bsl_r(t305, t306, x37);
							}
						}
						let t307 = t255 & live;
						let t308 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t309 = t227 & x12;
					let mut t310: R<2> = x12;
					if any(&t309) {
						let t311 = lt64(x35, splat64(250u64));
						let t312 = ge64(x32, splat64(250u64));
						let t313 = t311 & t312;
						let t314 = t309 & !t313;
						let mut t315: R<2> = t313;
						if any(&t314) {
							let t316: R<4>;
							let t317 = bits(&t314);
							if t317.count_ones() <= 2 {
								let t318 = words4(x35);
								let mut t319 = [0u32; 16];
								let mut t320 = t317;
								while t320 != 0 {
									let j = t320.trailing_zeros() as usize;
									t320 &= t320 - 1;
									let t321 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), 8u64, (t318[8 + j] as u64) << 32 | t318[j] as u64);
									let t322: u64 = t321;
									t319[j] = t322 as u32;
									t319[8 + j] = (t322 >> 32) as u32;
								}
								t316 = regs4(t319);
							} else {
								let t323 = splat64(8u64);
								t316 = ifa48334e9f5ddb03(l, lid0, t314, t323, x35);
							}
							let t324 = lt64(t316, x32);
							t315 = bsl_r(t314, t324, t315);
						}
						t310 = bsl_r(t309, t315, t310);
					}
					let t325 = t227 & t310;
					{
						let t326 = splat(2u32);
						x27 = bsl_r(t325, t326, x27);
					}
					let t327 = t227 & !t310;
					{
						let t328 = ge64(x36, splat64(250u64));
						let t329 = t328 | x37;
						let t330 = t327 & t329;
						{
							let t331 = splat(1u32);
							x27 = bsl_r(t330, t331, x27);
						}
					}
				}
			}
			let t332 = x5 + t7;
			let t333 = words2(t332);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t333[j] as usize * 1));
		}
	}
}

/// `wave_source_write_items_n`.
#[inline]
pub(super) unsafe fn icc63a99b1defb171(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `state_live`.
pub(super) unsafe fn iccacc8b505a3d838(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = ief9a5e5d927dcf60(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i46e8369a64d201c9(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

