//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_given`.
pub(super) unsafe fn i85add0f8eb51cf35(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 144);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 144);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 144);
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
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 144);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 144);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 144);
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
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
				let t63 = i474a265e40a40c8b(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = ifa5416d775b96cdf(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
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
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 144);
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
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 144);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 144);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 144);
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
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 144);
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
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 144);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 144);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 144);
					let t126 = splat(x6);
					let t127 = i475c2383d8ba51d9(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 144);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 144);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 144);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = i475c2383d8ba51d9(l, lid0, t120, t129, t131, x3, x4, x5, t141);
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
						let t155 = ld_u64(x0b as *const u8, t154, 144);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 144);
						let t158 = splat(x6);
						let t159 = i475c2383d8ba51d9(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 144);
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

/// `n_add`.
pub(super) unsafe fn i85c279888c4e1613(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_node_col`.
pub(super) unsafe fn i85d1fdb37ae7eb81(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(3u32);
		let t7 = ceq_r(x0, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, t0, t8);
		}
		{
			let t11 = splat(6u32);
			let t12 = ceq_r(x0, t11);
			let mut t13 = Z2;
			let t14 = t10 & t12;
			let t15 = t10 & !t12;
			{
				let t16 = splat(4294967295u32);
				t13 = bsl_r(t14, t16, t13);
			}
			{
				let t17 = splat(1u32);
				t13 = bsl_r(t15, t17, t13);
			}
			t8 = bsl_r(t10, t13, t8);
		}
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `wave_filter_scan_items_inner`.
pub(super) unsafe fn i85f2f30359ba5709(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i032d8f467052d4eb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i032d8f467052d4eb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_child`.
pub(super) unsafe fn i860bfbfeb8515542(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i79663a4cc72b7b73(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i9c7fe64791786153(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `probe_order`.
pub(super) unsafe fn i861a343857d6449d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z2; 17];
	let [mut x2, mut x13] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	vst1q_u32(t6xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t6xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t6yl.as_mut_ptr().add(4), t4[1]); vst1q_u32(t6yh.as_mut_ptr().add(4), t5[1]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<2> = R([vld1q_u32(t6xl.as_ptr().add(0)), vld1q_u32(t6xl.as_ptr().add(4))]);
	let t8: R<2> = R([vld1q_u32(t6xh.as_ptr().add(0)), vld1q_u32(t6xh.as_ptr().add(4))]);
	let t9 = cat_w(t7, t8);
	x3 = lo(t9);
	let t10 = splat(40u32);
	let t11 = x3 + t10;
	x4 = ie9d32d32f2cbad6b(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13 = x3 + t12;
	x5 = ie9d32d32f2cbad6b(l, lid0, live, x2, t13);
	let t14 = x3 + t10;
	let t15 = i1c43e472eaa43ec5(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(172u64);
	sta_u32(t16, live, t15);
	let t17 = Z2;
	x6 = t17;
	x7 = x4;
	let t18 = cne_r(x5, t17);
	let t19 = live & t18;
	{
		let t20 = x3 + t12;
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words4(x2);
			let t24 = words2(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			t21 = i1c43e472eaa43ec5(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29 = clt_r(x9, x5);
			let t30 = t28 & t29;
			let mut t31: R<2> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33 = t32 * x9;
				let t34 = x8 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x2 + cat_w(t35, Z2);
				let t37 = lda_u64(t36, t30);
				let t38: R<4>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = words4(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = regs4(t41);
				} else {
					t38 = i67f0783701390ef3(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = bsl_r(t30, t45, t31);
			}
			t28 = t28 & t31;
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = x9 - t28;
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48 = clt_r(x10, x5);
			let t49 = t47 & t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52 = t51 * x10;
				let t53 = x8 + t52;
				let t54: R<2> = lo(t53);
				let t55 = x2 + cat_w(t54, Z2);
				let t56 = lda_u64(t55, t49);
				let t57: R<4>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = words4(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = regs4(t60);
				} else {
					t57 = i67f0783701390ef3(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = bsl_r(t49, t64, t50);
			}
			t47 = t47 & t50;
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = x10 - t47;
		}
		let t66 = cgt_r(x9, t17);
		let mut t67 = Z2;
		let t68 = t19 & t66;
		let t69 = t19 & !t66;
		{
			let t70 = splat(1u32);
			let t71 = x9 - t70;
			t67 = bsl_r(t68, t71, t67);
		}
		{
			t67 = bsl_r(t69, t17, t67);
		}
		let t72 = splat(64u32);
		let t73 = t67 * t72;
		x6 = bsl_r(t19, t73, x6);
		let t74 = x10 * t72;
		let t75 = clt_r(t74, x4);
		let mut t76 = Z2;
		let t77 = t19 & t75;
		let t78 = t19 & !t75;
		{
			let t79 = x10 * t72;
			t76 = bsl_r(t77, t79, t76);
		}
		{
			t76 = bsl_r(t78, x4, t76);
		}
		x7 = bsl_r(t19, t76, x7);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82 = x3 + t81;
	x12 = ie9d32d32f2cbad6b(l, lid0, live, x2, t82);
	let t83 = cne_r(x12, t17);
	let t84 = x0 + splat64(136u64);
	let t85 = lda_u32(t84, live);
	let t86 = cge_r(t85, x11);
	let t87 = t83 & t86;
	let t88 = live & t87;
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91 = clt_r(t90, x11);
			t89 = t89 & t91;
			if !any(&t89) { break; }
			let t92: R<4>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = words4(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = regs4(t95);
			} else {
				t92 = i67f0783701390ef3(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = bsl_w(t89, t100, x13);
			let t101 = t89 & live;
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103 = x3 + t81;
		let t104: R<2>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = words4(x2);
			let t107 = words2(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = regs2(t108);
		} else {
			t104 = i1c43e472eaa43ec5(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = lo(t111);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z2;
		loop {
			let t114 = clt_r(x18, x7);
			t112 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t112[r], t113[r]), t114[r])));
			if !any(&t112) { break; }
			let t115 = x15 + x18;
			let t116: R<2> = lo(t115);
			let t117 = x2 + cat_w(t116, Z2);
			let t118 = lda_u8(t117, t112);
			let t119 = ceq_r(t118, x16);
			let t120 = t112 & t119;
			let mut t121: R<2> = t119;
			if any(&t120) {
				let t122 = iccc16d8e4f114e74(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124 = ceq_r(t122, t123);
				t121 = bsl_r(t120, t124, t121);
			}
			let t125 = t112 & t121;
			if any(&t125) {
				x17 = bsl_r(t125, x18, x17);
				t113 = t113 | t125;
			}
			let t126: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t112[r], live[r]), t113[r])));
			let t127 = splat(1u32);
			let t128 = x18 + t127;
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130 = clt_r(x17, x7);
		let t131 = t88 & t130;
		{
			let t132 = splat(1u32);
			let t133 = x17 + t132;
			x19 = bsl_r(t131, t133, x19);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = words4(x2);
						let mut x2_j: *const u8 = ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = words2(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = words2(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = words2(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = words2(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words2(x19);
						t144[j] = x19_j as u32;
						x19 = regs2(t144);
					}
					break;
				}
				let t145 = clt_r(x19, x7);
				let t146 = x15 + x19;
				let t147: R<2> = lo(t146);
				let t148 = x2 + cat_w(t147, Z2);
				let t149 = lda_u8(t148, t134);
				let t150 = ceq_r(t149, x16);
				let t151 = t145 & t150;
				t134 = t134 & t151;
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = x19 - t134;
			}
			let mut t153 = t131;
			loop {
				let t154 = x17 + t132;
				let t155 = cgt_r(x19, t154);
				let t156 = t153 & t155;
				let mut t157: R<2> = t155;
				if any(&t156) {
					let t158 = x19 - t132;
					let t159 = iccc16d8e4f114e74(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161 = cne_r(t159, t160);
					t157 = bsl_r(t156, t161, t157);
				}
				t153 = t153 & t157;
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = x19 + t153;
			}
		}
		let t163 = x0 + splat64(160u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(164u64);
		sta_u32(t164, t88, x19);
		live = live & !t88;
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166 = clt_r(x6, x7);
			t165 = t165 & t166;
			if !any(&t165) { break; }
			let t167 = x6 + x7;
			x20 = R(core::array::from_fn(|r| vshlq_u32(t167[r], vdupq_n_s32(-1))));
			let t168 = x0 + splat64(136u64);
			let t169 = lda_u32(t168, t165);
			let t170 = iccc16d8e4f114e74(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t170[r]), vreinterpretq_s32_u32(t171[r]))));
			let t173 = t165 & t172;
			{
				let t174 = splat(1u32);
				let t175 = x20 + t174;
				x6 = bsl_r(t173, t175, x6);
			}
			let t176 = t165 & !t172;
			{
				x7 = bsl_r(t176, x20, x7);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178 = clt_r(x21, x4);
			let t179 = t177 & t178;
			let mut t180: R<2> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(136u64);
				let t182 = lda_u32(t181, t179);
				let t183 = iccc16d8e4f114e74(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185 = ceq_r(t183, t184);
				t180 = bsl_r(t179, t185, t180);
			}
			t177 = t177 & t180;
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = x21 - t177;
		}
		let t187 = x0 + splat64(160u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(164u64);
		sta_u32(t188, live, x21);
	}
}

/// `wn_key`.
pub(super) unsafe fn i862aac0548088854(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool, x5: i64, x6: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x7 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 0u32);
	x8 = 0u32;
	loop {
		if !(x8 < x7) { break; }
		let t0: i64;
		if ((x8) < (x3)) {
			t0 = (x1.wrapping_add((x2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const i64).read_unaligned();
		} else {
			t0 = 0i64;
		}
		(x6.wrapping_add((x8 as u64).wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t0);
		let t1 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	if x4 {
		(x6.wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x5);
	}
	let t2: u32;
	if x4 {
		t2 = 1u32;
	} else {
		t2 = 0u32;
	}
	res = x7.wrapping_add(t2);
	return res;
}

/// `wv_owner`.
pub(super) unsafe fn i8651d39cc92f5b48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
		t2 = if32a785b3af23fd0(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `sk_clear_form`.
pub(super) unsafe fn i8658ba6f8ff7fb00(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3 = clt_r(t1, t2);
			if !all(&t3) { break; }
			let t4 = Z2;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			vst1q_u32(t5.add(4), t4[1]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9 = clt_r(t7, t8);
			t6 = t6 & t9;
			if !any(&t6) { break; }
			let t10 = Z2;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
				vst1q_u32(t11.add(4), t10[1]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12 = t6 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = Z2;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			vst1q_u32(t17.add(4), t16[1]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21 = clt_r(t19, t20);
			t18 = t18 & t21;
			if !any(&t18) { break; }
			let t22 = Z2;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
				vst1q_u32(t23.add(4), t22[1]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24 = t18 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `wn_needs`.
pub(super) unsafe fn i866100985e805f2d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x9 = x1;
	let t1 = ibaed5e5c5d63618b(l, lid0, live, x0);
	let t2 = live & t1;
	if any(&t2) {
		let t3: R<2>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, 44u32);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			t3 = i054bbcdc25dfe1b6(l, lid0, t2, x0, 44u32);
		}
		x10 = t3;
		let t9: R<2>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 48u32);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			t9 = i054bbcdc25dfe1b6(l, lid0, t2, x0, 48u32);
		}
		x11 = t9;
		let t15: R<2>;
		let t16 = bits(&t2);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let mut t18 = [0u32; 8];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, 0u32);
				t18[j] = t20;
			}
			t15 = regs2(t18);
		} else {
			t15 = i054bbcdc25dfe1b6(l, lid0, t2, x0, 0u32);
		}
		let t21 = cgt_r(x1, t15);
		let t22 = t2 & !t21;
		let mut t23: R<2> = t21;
		if any(&t22) {
			let t24: R<2>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = words4(x0);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, 8u32);
					t27[j] = t29;
				}
				t24 = regs2(t27);
			} else {
				t24 = i054bbcdc25dfe1b6(l, lid0, t22, x0, 8u32);
			}
			let t30 = t24 + x2;
			let t31 = splat(2u32);
			let t32 = t31 * t30;
			let t33: R<2>;
			let t34 = bits(&t22);
			if t34.count_ones() <= 2 {
				let t35 = words4(x0);
				let mut t36 = [0u32; 8];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, 4u32);
					t36[j] = t38;
				}
				t33 = regs2(t36);
			} else {
				t33 = i054bbcdc25dfe1b6(l, lid0, t22, x0, 4u32);
			}
			let t39 = cgt_r(t32, t33);
			t23 = bsl_r(t22, t39, t23);
		}
		let t40 = t2 & !t23;
		let mut t41: R<2> = t23;
		if any(&t40) {
			let t42: R<2>;
			let t43 = bits(&t40);
			if t43.count_ones() <= 2 {
				let t44 = words4(x0);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, 20u32);
					t45[j] = t47;
				}
				t42 = regs2(t45);
			} else {
				t42 = i054bbcdc25dfe1b6(l, lid0, t40, x0, 20u32);
			}
			let t48 = t42 + x3;
			let t49 = splat(2u32);
			let t50 = t49 * t48;
			let t51: R<2>;
			let t52 = bits(&t40);
			if t52.count_ones() <= 2 {
				let t53 = words4(x0);
				let mut t54 = [0u32; 8];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, 16u32);
					t54[j] = t56;
				}
				t51 = regs2(t54);
			} else {
				t51 = i054bbcdc25dfe1b6(l, lid0, t40, x0, 16u32);
			}
			let t57 = cgt_r(t50, t51);
			t41 = bsl_r(t40, t57, t41);
		}
		let t58 = t2 & !t41;
		let mut t59: R<2> = t41;
		if any(&t58) {
			let t60 = x10 + x4;
			let t61: R<2>;
			let t62 = bits(&t58);
			if t62.count_ones() <= 2 {
				let t63 = words4(x0);
				let mut t64 = [0u32; 8];
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, 40u32);
					t64[j] = t66;
				}
				t61 = regs2(t64);
			} else {
				t61 = i054bbcdc25dfe1b6(l, lid0, t58, x0, 40u32);
			}
			let t67 = cgt_r(t60, t61);
			t59 = bsl_r(t58, t67, t59);
		}
		let t68 = x10 - x11;
		let t69 = cgt_r(x11, x4);
		let mut t70 = Z2;
		let t71 = t2 & t69;
		let t72 = t2 & !t69;
		{
			t70 = bsl_r(t71, x11, t70);
		}
		{
			t70 = bsl_r(t72, x4, t70);
		}
		let t73 = cgt_r(t68, t70);
		x12 = t59 | t73;
		let t74 = !x12;
		let t75 = t2 & t74;
		{
			let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t75, t76, res);
			live = live & !t75;
		}
		let t77 = t2 & live;
		if any(&t77) {
			let t78: R<2>;
			let t79 = bits(&t77);
			if t79.count_ones() <= 2 {
				let t80 = words4(x0);
				let mut t81 = [0u32; 8];
				let mut t82 = t79;
				while t82 != 0 {
					let j = t82.trailing_zeros() as usize;
					t82 &= t82 - 1;
					let t83 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, 12u32);
					t81[j] = t83;
				}
				t78 = regs2(t81);
			} else {
				t78 = i054bbcdc25dfe1b6(l, lid0, t77, x0, 12u32);
			}
			x6 = bsl_r(t77, t78, x6);
			let t84: R<2>;
			let t85 = bits(&t77);
			if t85.count_ones() <= 2 {
				let t86 = words4(x0);
				let mut t87 = [0u32; 8];
				let mut t88 = t85;
				while t88 != 0 {
					let j = t88.trailing_zeros() as usize;
					t88 &= t88 - 1;
					let t89 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, 24u32);
					t87[j] = t89;
				}
				t84 = regs2(t87);
			} else {
				t84 = i054bbcdc25dfe1b6(l, lid0, t77, x0, 24u32);
			}
			x7 = bsl_r(t77, t84, x7);
			x8 = bsl_r(t77, x11, x8);
			let t90: R<2>;
			let t91 = bits(&t77);
			if t91.count_ones() <= 2 {
				let t92 = words4(x0);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8, 0u32);
					t93[j] = t95;
				}
				t90 = regs2(t93);
			} else {
				t90 = i054bbcdc25dfe1b6(l, lid0, t77, x0, 0u32);
			}
			let t96 = cgt_r(t90, x9);
			let t97 = t77 & t96;
			{
				let t98: R<2>;
				let t99 = bits(&t97);
				if t99.count_ones() <= 2 {
					let t100 = words4(x0);
					let mut t101 = [0u32; 8];
					let mut t102 = t99;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, 0u32);
						t101[j] = t103;
					}
					t98 = regs2(t101);
				} else {
					t98 = i054bbcdc25dfe1b6(l, lid0, t97, x0, 0u32);
				}
				x9 = bsl_r(t97, t98, x9);
			}
		}
	}
	if any(&live) {
		let t104 = bits(&live);
		if t104 != 0 {
		    let j = 31 - t104.leading_zeros() as usize;
		    (x5 as *mut u32).write_unaligned(words2(x9)[j]);
		}
		let t105 = x6 + x2;
		let t106 = splat(4u32);
		let t107 = t106 * t105;
		let t108: R<2>;
		let t109 = bits(&live);
		if t109.count_ones() <= 2 {
			let t110 = words2(t107);
			let mut t111 = [0u32; 8];
			let mut t112 = t109;
			while t112 != 0 {
				let j = t112.trailing_zeros() as usize;
				t112 &= t112 - 1;
				let t113 = ie17c5245cd2672f2(l, lid0, splat(u32::MAX), t110[j]);
				t111[j] = t113;
			}
			t108 = regs2(t111);
		} else {
			t108 = i1b1f42977ffbce73(l, lid0, live, t107);
		}
		let t114 = bits(&live);
		if t114 != 0 {
		    let j = 31 - t114.leading_zeros() as usize;
		    (x5.wrapping_add(4usize) as *mut u32).write_unaligned(words2(t108)[j]);
		}
		let t115 = x7 + x3;
		let t116 = t106 * t115;
		let t117: R<2>;
		let t118 = bits(&live);
		if t118.count_ones() <= 2 {
			let t119 = words2(t116);
			let mut t120 = [0u32; 8];
			let mut t121 = t118;
			while t121 != 0 {
				let j = t121.trailing_zeros() as usize;
				t121 &= t121 - 1;
				let t122 = ie17c5245cd2672f2(l, lid0, splat(u32::MAX), t119[j]);
				t120[j] = t122;
			}
			t117 = regs2(t120);
		} else {
			t117 = i1b1f42977ffbce73(l, lid0, live, t116);
		}
		let t123 = bits(&live);
		if t123 != 0 {
		    let j = 31 - t123.leading_zeros() as usize;
		    (x5.wrapping_add(8usize) as *mut u32).write_unaligned(words2(t117)[j]);
		}
		let t124 = x8 + x4;
		let t125 = splat(2u32);
		let t126 = t125 * t124;
		let t127 = splat(1024u32);
		let t128 = cgt_r(t126, t127);
		let mut t129 = Z2;
		let t130 = live & t128;
		let t131 = live & !t128;
		{
			let t132 = x8 + x4;
			let t133 = t125 * t132;
			t129 = bsl_r(t130, t133, t129);
		}
		{
			t129 = bsl_r(t131, t127, t129);
		}
		let t134 = bits(&live);
		if t134 != 0 {
		    let j = 31 - t134.leading_zeros() as usize;
		    (x5.wrapping_add(12usize) as *mut u32).write_unaligned(words2(t129)[j]);
		}
		let t135 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t135, res);
		live = live & !live;
	}
	res
}

/// `ch_mark_ranges`.
pub(super) unsafe fn i8684f30f71831910(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = x4.wrapping_add(48u32);
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = ib9586f6cc7133904(l, lid0, live, x0, x6);
		x9 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x11 = x9 & (!503316480u32);
		x12 = 0i32 != 0;
		let t0 = i25dfb0cd1e3e9af8(l, lid0, live, x0, x6);
		let mut t1: bool = t0;
		if t1 {
			t1 = x10 != 4294967295u32;
		}
		if t1 {
			x13 = x8;
			x14 = x7.wrapping_add(1u32);
			loop {
				if !(x14 < x5) { break; }
				let mut t2: bool = (x0.wrapping_add((x13 as u64) as usize) as *const u32).read_unaligned() == 5u32;
				if t2 {
					let t3: u32 = (x0.wrapping_add((x13.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
					t2 = i0ef2788898beeb2c(l, lid0, live, t3);
				}
				let mut t4: bool = t2;
				if t4 {
					let t5 = ic0f7c4606b1d1be4(l, lid0, live, x0, x13, x10, 0u32);
					t4 = t5 != 0u32;
				}
				if t4 {
					x12 = 1i32 != 0;
				}
				x13 = ib9586f6cc7133904(l, lid0, live, x0, x13);
				let t6 = x14;
				x14 = x14.wrapping_add(1u32);
			}
		}
		if x12 {
			x15 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			let mut t7: bool = x15 == x3;
			if !t7 {
				t7 = i4ad3bd43ee4dd093(l, lid0, live, x0, x1, x2, x15, x3);
			}
			if t7 {
				x11 = x11 | 268435456u32;
			} else {
				let t8 = i3d1f530a7b38cab8(l, lid0, live, x0, x6, x5.wrapping_sub(1u32).wrapping_sub(x7));
				x11 = x11 | t8.wrapping_shl(25u32 as u32);
			}
		}
		(x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x11);
		x6 = x8;
		let t9 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i869413db8f06df9c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	res = i73aee4535311dec9(l, lid0, live, x6, x9);
	return res;
}

/// `bloom_words`.
pub(super) unsafe fn i86be5c68b4e5ff9a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i86d79f21cbc1c474(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10 = x1 - t9;
		let t11: R<4>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(t7);
			let t14 = words2(t10);
			let t15 = words2(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = regs4(t16);
		} else {
			t11 = i1c5ec8f209decd30(l, lid0, t5, t7, t10, x2);
		}
		res = bsl_w(t5, t11, res);
		live = live & !t5;
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23 = live & t22;
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<4>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t23, t25, x1, x2);
			}
			res = bsl_w(t23, t26, res);
			live = live & !t23;
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rel_get`.
pub(super) unsafe fn i86f245fc0d0797d7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = live & t5;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z2;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z2;
			let t11 = splat(8u32);
			let t12 = x10 + t11;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16 = x10 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			x13 = lda_u64(t18, t7);
			let t19 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t19[r])));
			let t20 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
			let t21 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(255))));
			let t22 = cne_r(x20, t4);
			let t23 = t7 & t22;
			if any(&t23) {
				let t24 = splat(4u32);
				let t25 = x10 + t24;
				let t26: R<2> = lo(t25);
				let t27 = x0 + cat_w(t26, Z2);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = x21 & t28;
				let t29 = cne_r(x22, t0);
				let mut t30 = Z2;
				let t31 = t23 & t29;
				let t32 = t23 & !t29;
				{
					let t33 = splat(x8);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					t30 = bsl_r(t32, x10, t30);
				}
				x23 = t30;
				let t34: R<2> = lo(x13);
				x24 = x23 + t34;
				let t35 = splat(152u32);
				let t36 = x10 + t35;
				let t37: R<2> = lo(t36);
				let t38 = x0 + cat_w(t37, Z2);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40 = x10 + t39;
				let t41: R<2> = lo(t40);
				let t42 = x0 + cat_w(t41, Z2);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t43[r])));
				let t44 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r])));
				let t45 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(255))));
				let t46: R<2> = lo(x25);
				x30 = x10 + t46;
				let t47 = cne_r(x29, t4);
				let mut t48 = Z2;
				let t49 = t23 & t47;
				let t50 = t23 & !t47;
				{
					t48 = bsl_r(t49, x30, t48);
				}
				{
					t48 = bsl_r(t50, x24, t48);
				}
				x31 = t48;
				x32 = x31;
				x10 = bsl_r(t23, x32, x10);
				t10 = t10 | t23;
			}
			let t51 = t7 & !t22;
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_r(t51, x33, x11);
				x12 = bsl_r(t51, x34, x12);
				t8 = t8 | t51;
			}
		}
		x35 = x6 - x12;
		let t52 = splat(40u32);
		x36 = x11 + t52;
		let t53: R<4>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = words4(x0);
			let t56 = words2(x36);
			let t57 = words2(x35);
			let t58 = words2(x7);
			let mut t59 = [0u32; 16];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[8 + j] = vgetq_lane_u32::<0>(t61[2]);
			}
			t53 = regs4(t59);
		} else {
			t53 = id99151583d553e8f(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t62 = live & !t5;
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t64: R<4>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = words4(x0);
			let t67 = words2(x40);
			let t68 = words2(x7);
			let mut t69 = [0u32; 16];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
			}
			t64 = regs4(t69);
		} else {
			let t72 = splat(x41);
			t64 = id99151583d553e8f(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = bsl_w(t62, x43, x9);
	}
	res = x9;
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn i86f4914f715e4109(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

/// `po_cheaper`.
pub(super) unsafe fn i87327cd8dd0f58b9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u64, x2: u32, x3: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `rr_leaf`.
pub(super) unsafe fn i873dec13b6db2788(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i19c8965c019fef68(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie34c4b48ba7d2636(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = ie34c4b48ba7d2636(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10 = ceq_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i8761ef5d4acfda15(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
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
		let t14 = t13 & live;
		if any(&t14) {
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t16: R<2>;
			let t17 = bits(&live);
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
				t16 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25 = x5 & t24;
			let t26: R<4>;
			let t27 = bits(&live);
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
				t26 = ic65a01c882b55ec6(l, lid0, live, x0, x1, t16, t25, 8u32);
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
			let t47 = live & t46;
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

/// `probe_open`.
pub(super) unsafe fn i876ab0ae8fcbb9a6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i73e42819266dde6d(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(16usize) as *mut u8, 80); }
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(164usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		let mut t2: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 0u32;
		if t2 {
			t2 = (x0.wrapping_add(184usize) as *const u32).read_unaligned() == 4294967295u32;
		}
		t1 = t2;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t3 = i4d6c91b83dbac2f6(l, lid0, live, x0, 0u32);
		let t4: u64;
		if ((t3) < (16u32)) {
			let t5 = i4d6c91b83dbac2f6(l, lid0, live, x0, 0u32);
			t4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t5)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		x3 = t4;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(152usize) as *mut u32).write_unaligned(3u32);
		let t6 = ie86df168e04c778f(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t6);
		let t7 = ic0ae91276da04f33(l, lid0, live, x0, 0u32);
		let t8 = i0564154e4e0dd4d3(l, lid0, live, t7, x4);
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t8) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let mut t9: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() != 0u32;
	if t9 {
		let t10 = ica391756c013cc73(l, lid0, live, x0, x1);
		t9 = !t10;
	}
	if t9 {
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned());
		return;
	}
	let t11 = idd37da65b4fc1247(l, lid0, live, x0, t0.as_ptr());
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t13 = Z2;
		x5 = t13;
		let mut t14 = live;
		loop {
			let t15 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t16 = clt_r(x5, t15);
			let t17 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
			let t18 = clt_r(x5, t17);
			let t19 = t16 & t18;
			let t20 = t14 & t19;
			let mut t21: R<2> = t19;
			if any(&t20) {
				let t22 = ix_on(t20, x5);
				let t23 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t22, 1);
				let t24: R<2>;
				let t25 = bits(&t20);
				if t25.count_ones() <= 2 {
					let t26 = words2(x5);
					let mut t27 = [0u32; 8];
					let mut t28 = t25;
					while t28 != 0 {
						let j = t28.trailing_zeros() as usize;
						t28 &= t28 - 1;
						let t29 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, t26[j]);
						t27[j] = t29;
					}
					t24 = regs2(t27);
				} else {
					let t30 = splat64(x0 as usize as u64);
					t24 = icf0024cbfeca44f8(l, lid0, t20, t30, x5);
				}
				let t31 = ceq_r(t23, t24);
				t21 = bsl_r(t20, t31, t21);
			}
			t14 = t14 & t21;
			if !any(&t14) { break; }
			let t32 = x5;
			x5 = x5 - t14;
		}
		x6 = 0u32;
		let mut t33 = live;
		loop {
			let mut t34 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t35 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t34 = clt_r(x5, t35);
			}
			t33 = t33 & t34;
			if !any(&t33) { break; }
			let mut t36 = Z2;
			let mut t37: bool = x6 == 1u32;
			if t37 {
				t37 = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t38: bool = t37;
			if t38 {
				t38 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
			}
			let mut t39: bool = t38;
			if t39 {
				t39 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
			}
			if t39 {
				let t40: R<2>;
				let t41 = bits(&t33);
				if t41.count_ones() <= 2 {
					let mut t42 = [0u32; 8];
					let mut t43 = t41;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, 0u32);
						t42[j] = t44;
					}
					t40 = regs2(t42);
				} else {
					let t45 = i4d6c91b83dbac2f6(l, lid0, t33, x0, 0u32);
					t40 = splat(t45);
				}
				let t46: R<4>;
				let t47 = bits(&t33);
				if t47.count_ones() <= 2 {
					let t48 = words2(t40);
					let mut t49 = [0u32; 16];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i628b15295eef7236(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t48[j]);
						let t52: u64 = t51 as usize as u64;
						t49[j] = t52 as u32;
						t49[8 + j] = (t52 >> 32) as u32;
					}
					t46 = regs4(t49);
				} else {
					let t53 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t46 = i36d67f34075042e9(l, lid0, t33, t53, t40);
				}
				x7 = t46;
				let t54 = addrs_w(x7, t33);
				let t55 = ne64(x7, splat64(0u64));
				let t56 = t33 & t55;
				if any(&t56) {
					let t57: R<4>;
					let t58 = bits(&t56);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 16];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), x0, 0u32);
							let t62: u64 = t61 as u64;
							t59[j] = t62 as u32;
							t59[8 + j] = (t62 >> 32) as u32;
						}
						t57 = regs4(t59);
					} else {
						let t63 = ic0ae91276da04f33(l, lid0, t56, x0, 0u32);
						t57 = splat64(t63 as u64);
					}
					let t64 = i581794477f5ef7a3(l, lid0, t56, x7, t57);
					let t65 = iota(0u32);
					let t66 = ix_on(t56, t65);
					let t67 = ld_u32((t64.as_ptr() as *const u8) as *const u8, t66, 8);
					x8_0 = bsl_r(t56, t67, x8_0);
					let t68 = ix_on(t56, t65);
					let t69 = ld_u32((t64.as_ptr() as *const u8).wrapping_add(4) as *const u8, t68, 8);
					x8_4 = bsl_r(t56, t69, x8_4);
					if any(&t56) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t70 = x7 + splat64(136u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t54[j].wrapping_add(136u64 as u64 as usize));
					let t72 = t70 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t73: u64 = 1i64 as u64;
					let t74 = splat(t73 as u32);
					let t75 = splat((t73 >> 32) as u32);
					let (mut t76xl, mut t76xh, mut t76yl, mut t76yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t76xl.as_mut_ptr().add(0), t72[0]); vst1q_u32(t76xh.as_mut_ptr().add(0), t72[2]); vst1q_u32(t76yl.as_mut_ptr().add(0), t74[0]); vst1q_u32(t76yh.as_mut_ptr().add(0), t75[0]);
					vst1q_u32(t76xl.as_mut_ptr().add(4), t72[1]); vst1q_u32(t76xh.as_mut_ptr().add(4), t72[3]); vst1q_u32(t76yl.as_mut_ptr().add(4), t74[1]); vst1q_u32(t76yh.as_mut_ptr().add(4), t75[1]);
					for j in 0..8 { let q = (((t76xh[j] as u64) << 32 | t76xl[j] as u64) as i64).checked_div(((t76yh[j] as u64) << 32 | t76yl[j] as u64) as i64).unwrap_or(0) as u64; t76xl[j] = q as u32; t76xh[j] = (q >> 32) as u32; }
					let t77: R<2> = R([vld1q_u32(t76xl.as_ptr().add(0)), vld1q_u32(t76xl.as_ptr().add(4))]);
					let t78: R<2> = R([vld1q_u32(t76xh.as_ptr().add(0)), vld1q_u32(t76xh.as_ptr().add(4))]);
					let t79 = cat_w(t77, t78);
					let t80: R<2> = lo(t79);
					let t81 = bits(&t56);
					if t81 != 0 {
					    let j = 31 - t81.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(words2(t80)[j]);
					}
					let t82 = bits(&t56);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x8_0)[j]);
					}
					let t83 = bits(&t56);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(x8_4)[j]);
					}
					live = live & !t56;
				}
			}
			let t84: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t36[r])));
			if any(&t84) {
				x9 = 0u32;
				let t85: R<2>;
				let t86 = bits(&t84);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t0.as_ptr());
						t87[j] = t89;
					}
					t85 = regs2(t87);
				} else {
					let t90 = i8eb4362199b4fe16(l, lid0, t84, t0.as_ptr());
					t85 = splat(t90);
				}
				x10 = t85;
				let mut t91 = t84;
				loop {
					let t92 = splat(x9);
					let t93 = clt_r(t92, x10);
					t91 = t91 & t93;
					if !any(&t91) { break; }
					let mut t94 = Z2;
					let t95: R<4>;
					let t96 = bits(&t91);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 16];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t100: u64 = t99 as usize as u64;
							t97[j] = t100 as u32;
							t97[8 + j] = (t100 >> 32) as u32;
						}
						t95 = regs4(t97);
					} else {
						let t101 = ic74a0ba20f882411(l, lid0, t91, t0.as_ptr(), x9);
						t95 = splat64(t101 as usize as u64);
					}
					x11 = t95;
					let t102 = addrs_w(x11, t91);
					let t103 = x11 + splat64(0u64);
					let t104: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
					let t105 = x11 + splat64(4u64);
					let t106: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
					let t107: R<2>;
					if ((x6) == (0u32)) {
						let t108 = splat(2u32);
						let t109 = ceq_r(x13, t108);
						let t110 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t111 = cge_r(x12, t110);
						let t112 = t109 & t111;
						t107 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r])));
					} else {
						let t113 = ceq_r(x13, t13);
						let t114 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t115 = ceq_r(x12, t114);
						let t116 = t113 & t115;
						t107 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t116[r])));
					}
					x14 = tst_r(t107, t107);
					x15 = 0u32;
					let mut t117 = t91;
					loop {
						let t118: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[r])));
						t117 = t117 & t118;
						if !any(&t117) { break; }
						let t119: R<2>;
						let t120 = bits(&t117);
						if t120.count_ones() <= 2 {
							let t121 = words4(x11);
							let mut t122 = [0u32; 8];
							let mut t123 = t120;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, x15);
								t122[j] = t124;
							}
							t119 = regs2(t122);
						} else {
							let t125 = splat(x15);
							t119 = ifb0d6a70d95b3f3a(l, lid0, t117, x11, t125);
						}
						let t126: R<2>;
						let t127 = bits(&t117);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 8];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, x15);
								t128[j] = t130;
							}
							t126 = regs2(t128);
						} else {
							let t131 = i4d6c91b83dbac2f6(l, lid0, t117, x0, x15);
							t126 = splat(t131);
						}
						let t132 = ceq_r(t119, t126);
						x14 = bsl_r(t117, t132, x14);
						let t133 = t117 & live;
						let t134 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t135 = !x14;
					let t136 = t91 & t135;
					if any(&t136) {
						t94 = t94 | t136;
					}
					let t137: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t91[r], live[r]), t94[r])));
					if any(&t137) {
						if ((x6) == (0u32)) {
							if any(&t137) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t138 = splat64(x0 as usize as u64);
							i99c1e613c9cca619(l, lid0, t137, t138, x11);
							live = live & !t137;
						}
						let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t137[r], live[r]), t94[r])));
						if any(&t139) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t140: R<4>;
								let t141 = bits(&t139);
								if t141.count_ones() <= 2 {
									let mut t142 = [0u32; 16];
									let mut t143 = t141;
									while t143 != 0 {
										let j = t143.trailing_zeros() as usize;
										t143 &= t143 - 1;
										let t144 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), x0, x17);
										let t145: u64 = t144 as u64;
										t142[j] = t145 as u32;
										t142[8 + j] = (t145 >> 32) as u32;
									}
									t140 = regs4(t142);
								} else {
									let t146 = ic0ae91276da04f33(l, lid0, t139, x0, x17);
									t140 = splat64(t146 as u64);
								}
								let t147: R<4>;
								let t148 = bits(&t139);
								if t148.count_ones() <= 2 {
									let t149 = words4(x16);
									let t150 = words4(t140);
									let mut t151 = [0u32; 16];
									let mut t152 = t148;
									while t152 != 0 {
										let j = t152.trailing_zeros() as usize;
										t152 &= t152 - 1;
										let t153 = i643aab572f1ef094(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t149[8 + j] as u64) << 32 | t149[j] as u64, (t150[8 + j] as u64) << 32 | t150[j] as u64);
										let t154: u64 = t153;
										t151[j] = t154 as u32;
										t151[8 + j] = (t154 >> 32) as u32;
									}
									t147 = regs4(t151);
								} else {
									let t155 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t147 = icc0936314fd6ce59(l, lid0, t139, t155, 0u32, x16, t140);
								}
								x16 = t147;
								let t156 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t157: R<4>;
							let t158 = bits(&t139);
							if t158.count_ones() <= 2 {
								let t159 = words4(x16);
								let mut t160 = [0u32; 16];
								let mut t161 = t158;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i3e811829acc2f529(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t159[8 + j] as u64) << 32 | t159[j] as u64);
									let t163: u64 = t162;
									t160[j] = t163 as u32;
									t160[8 + j] = (t163 >> 32) as u32;
								}
								t157 = regs4(t160);
							} else {
								let t164 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t157 = i121ee0d20bc50bf1(l, lid0, t139, t164, 0u32, x9, x16);
							}
							x18 = t157;
							if any(&t139) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t139) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t165 = shr64(x18, 32u64 as u32);
							let t166: R<2> = lo(t165);
							let t167 = bits(&t139);
							if t167 != 0 {
							    let j = 31 - t167.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(t166)[j]);
							}
							let t168: R<2> = lo(x18);
							let t169 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t170 = t169 + t168;
							let t171 = bits(&t139);
							if t171 != 0 {
							    let j = 31 - t171.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(t170)[j]);
							}
							live = live & !t139;
						}
					}
					let t172 = t91 & live;
					let t173 = x9;
					x9 = x9.wrapping_add(1u32);
					t91 = t91 & live;
				}
			}
			let t174 = t33 & live;
			let t175 = x6;
			x6 = x6.wrapping_add(1u32);
			t33 = t33 & live;
		}
		if any(&live) {
			let t176 = ceq_r(x5, t13);
			let t177 = live & t176;
			{
				live = live & !t177;
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t178 = live;
				loop {
					let t179 = clt_r(x19, x20);
					t178 = t178 & t179;
					if !any(&t178) { break; }
					let t180 = x19 + x20;
					x21 = R(core::array::from_fn(|r| vshlq_u32(t180[r], vdupq_n_s32(-1))));
					let t181 = splat64(x0 as usize as u64);
					let t182 = i84e7df788385757b(l, lid0, t178, t181, t0.as_ptr(), x21, x5);
					let t183 = splat(0i32 as u32);
					let t184: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t182[r]), vreinterpretq_s32_u32(t183[r]))));
					let t185 = t178 & t184;
					{
						let t186 = splat(1u32);
						let t187 = x21 + t186;
						x19 = bsl_r(t185, t187, x19);
					}
					let t188 = t178 & !t184;
					{
						x20 = bsl_r(t188, x21, x20);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t189 = bits(&live);
				if t189 != 0 {
				    let j = 31 - t189.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(words2(x5)[j]);
				}
				let t190 = bits(&live);
				if t190 != 0 {
				    let j = 31 - t190.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x19)[j]);
				}
			}
		}
	}
}

/// `atoms_end`.
#[inline]
pub(super) unsafe fn i8789064763663711(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i87a14ebd6d99e5a9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = ie0560e2764323d37(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `wave_source_scan_items_inner`.
pub(super) unsafe fn i87ab4887845b6be4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i142b16e2015acf60(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i142b16e2015acf60(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `digest_before`.
pub(super) unsafe fn i87bec004ce9d64c0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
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
		let t4 = ld_u64(x1b as *const u8, t3, 104);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 104);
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
		let t20 = ld_u64(x1b as *const u8, t19, 104);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 104);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6))));
		let t24 = splat(8u32);
		let t25 = t24 * t23;
		let t26 = t22 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t20 + cat_w(t27, Z2);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 104);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 104);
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

/// `delta_sort_items`.
pub(super) unsafe fn i87c56e5e4d20cdae(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `named_row`.
pub(super) unsafe fn i87d009964d13ed11(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [0u8; 12];
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a1);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a2);
	x5 = Z2;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t0: u32 = ((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x8);
			let t1 = splat64(arg0 as usize as u64);
			let t2 = splat(a3 as u32);
			let t3 = splat(t0);
			let t4 = ib22974c45b223b2c(l, lid0, live, t1, t2, x2, t3);
			let t5 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t5] = bsl_w(live, t4, x7[t5]);
			let t6 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(a4 as u32);
		let t9 = i403078dbd803e843(l, lid0, live, t7, t8, &mut x7, &mut x9);
		let t10 = live & t9;
		{
			let t11 = splat(1u32.wrapping_shl(x6 as u32));
			let t12 = x5 | t11;
			x5 = bsl_r(t10, t12, x5);
			let t13 = iota(x3i);
			let t14 = words2(t13);
			stj_u32(t10, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 12));
		}
		let t15 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `wv_run_walk`.
pub(super) unsafe fn i8811c75e4bf974cd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: bool, x4: R<4>, x5: R<2>, mut x6: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z2; 6];
	let [mut x9, mut x10, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i70938383b8ec30c3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		res = bsl_r(t1, x6, res);
		live = live & !t1;
	}
	if any(&live) {
		let t2 = Z2;
		x7 = t2;
		x8 = ia28e5771f47320cb(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4 = ceq_r(x8, t3);
		let t5 = live & t4;
		{
			res = bsl_r(t5, x6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 144);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 144);
			let t11: R<4>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = words4(t10);
				let t14 = words2(x2);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t18 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[8 + j] = (t19 >> 32) as u32;
				}
				t11 = regs4(t15);
			} else {
				t11 = i9931b0c52996f4ab(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<2>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = words4(x10);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = regs2(t24);
			} else {
				t21 = i61236e0dd72aa90f(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = t21 - t27;
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 144);
			let t30: R<4>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = words4(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = regs4(t33);
			} else {
				t30 = i2f5f39f1efc582e8(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<2> = lo(x8);
			let t39 = x9 + cat_w(t38, Z2);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41 = cne_r(x13, t2);
				t40 = t40 & t41;
				if !any(&t40) { break; }
				let mut t42 = Z2;
				x14 = x13 - t27;
				x15 = i729a68dc435891d8(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43 = t40 & x15;
				{
					i9495b31cd8f4dbb3(l, lid0, t43, x12, 1u32);
				}
				let t44: R<2>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = words4(x10);
					let t47 = words2(x14);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = regs2(t48);
				} else {
					t44 = i3a9a1e2bf6fa96be(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t44[r]), vreinterpretq_s32_u32(t51[r]))));
				let t53 = t40 & t52;
				if any(&t53) {
					t42 = t42 | t53;
				}
				let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t40[r], live[r]), t42[r])));
				if any(&t54) {
					let t55: R<2>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 8];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t60 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = regs2(t57);
					} else {
						t55 = i9c8c0c548fd9c880(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61 = t54 & t55;
					let mut t62: R<2> = t55;
					if any(&t61) {
						let t63: R<4>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = words4(x10);
							let t66 = words2(x14);
							let t67 = words2(x11);
							let mut t68 = [0u32; 16];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[8 + j] = (t71 >> 32) as u32;
							}
							t63 = regs4(t68);
						} else {
							t63 = i1c5ec8f209decd30(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t72, 144);
						let t74: R<2> = lo(t73);
						let t75 = lt64s(cat_w(t74, Z2), t63);
						t62 = bsl_r(t61, t75, t62);
					}
					let t76 = t54 & t62;
					if any(&t76) {
						t42 = t42 | t76;
					}
					let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t54[r], live[r]), t42[r])));
					if any(&t77) {
						let t78 = iaf80c475f00f0911(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79 = !t78;
						let t80 = t77 & t79;
						if any(&t80) {
							t42 = t42 | t80;
						}
						let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t42[r])));
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83 = x14 | t82;
							let t84: R<2>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = words2(x1);
								let t87 = words2(t83);
								let t88 = words4(x4);
								let t89 = words2(x5);
								let t90 = words2(x6);
								let mut t91 = [0u32; 8];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t86[j], t87[j], 1i32, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = regs2(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = ib7f2e7b5b4ac997c(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = bsl_r(t81, t84, x6);
							if x3 {
								res = bsl_r(t81, x6, res);
								live = live & !t81;
							}
						}
					}
				}
				let t95 = t40 & live;
				if any(&t95) {
					let t96 = x13 - t27;
					let t97 = splat(4u32);
					let t98 = t97 * t96;
					let t99 = x7 + t98;
					let t100: R<2> = lo(t99);
					let t101 = x9 + cat_w(t100, Z2);
					let t102 = lda_u32(t101, t95);
					x13 = bsl_r(t95, t102, x13);
				}
				t40 = t40 & live;
			}
			if any(&live) {
				res = bsl_r(live, x6, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wv_gw_at`.
#[inline]
pub(super) unsafe fn i8822c234cfc1ffca(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i46a9a5b59f52e9ef(l, lid0, live, x0);
	res = t0.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `chains_finish_items_n`.
#[inline]
pub(super) unsafe fn i8846ccff97e40dc3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `enc_row`.
pub(super) unsafe fn i886b844b8c7216c4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t3, 192);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(84u64 as usize) as *const u8, t5, 192);
	let t7 = t6 + x1;
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t8, 192);
	let t10 = t7 * t9;
	let t11 = t10 + x2;
	let t12 = splat(4u32);
	let t13 = t12 * t11;
	let t14 = t4 + t13;
	let t15: R<2> = lo(t14);
	let t16 = t2 + cat_w(t15, Z2);
	let t17 = lda_u32(t16, live);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t18, 192);
	let mut t20x = [0u32; 8];
	let mut t20y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t20x.as_mut_ptr().add(4 * r), t17[r]); vst1q_u32(t20y.as_mut_ptr().add(4 * r), t19[r]); }
	for j in 0..8 { t20x[j] = (t20x[j] as u32).checked_rem(t20y[j] as u32).unwrap_or(0) as u32; }
	res = R([vld1q_u32(t20x.as_ptr().add(0)), vld1q_u32(t20x.as_ptr().add(4))]);
	return res;
}

/// `fx_n`.
#[inline]
pub(super) unsafe fn i88757a78aa575d89(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i888d2cecb13af4b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9fa008b4f0859a74(l, lid0, live, x0, x1, x2);
	let t1 = idda3c8c8c13610b5(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `ch_free`.
pub(super) unsafe fn i88a97e9b578f12f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
		if (((x0.wrapping_add((((x1).wrapping_add((4u32).wrapping_mul((8u32).wrapping_add((4u32).wrapping_mul(x2))))) as u64) as usize) as *const u32).read_unaligned()) == (6u32)) {
			res = 1i32 != 0;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `consolidate_sketch_items_inner`.
pub(super) unsafe fn i88c0b97016114b8f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i62b1e5b831c7d3bd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i62b1e5b831c7d3bd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_w64`.
pub(super) unsafe fn i89189c3cbb151930(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x2;
	let t2 = x1 + t1;
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = t0 * x2;
	let t6 = x1 + t5;
	let t7 = t6 + t0;
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<2> = lo(t9);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12: R<2> = lo(t4);
	res = cat_w(t12, Z2) | t11;
	return res;
}

/// `plan_lines_list_items_inner`.
pub(super) unsafe fn i892f8ec7e7f9901f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9830c0e16388d197(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9830c0e16388d197(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_nodes`.
#[inline]
pub(super) unsafe fn i8948885df89372e9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(40u64);
	let t1 = t0 + splat64(1u64.wrapping_mul(4u64));
	res = lda_u32(t1, live);
	return res;
}

/// `merge_stats_items_n`.
pub(super) unsafe fn i895478b2d0236b90(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i6bcabdf1de04efc4(l, lid0, live, t0.as_ptr(), x8);
		t4 = i3985493897ff55d0(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wave_join_write_items_inner`.
pub(super) unsafe fn i895556df423efaad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5291b4b61331818a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5291b4b61331818a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

