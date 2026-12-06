//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_window_inner`.
pub(super) unsafe fn i7fec47002015d152(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<2>; 6] = [Z2; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x37: u64 = 0;
	let [mut x23, mut x24, mut x25, mut x26, mut x34, mut x35, mut x36, mut x38, mut x39, mut x42, mut x44, mut x45] = [Z2; 12];
	let [mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x40, mut x41, mut x43, mut x46, mut x47] = [Z4; 12];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ibd9704073a446717(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = i40f09f01317e2427(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17 = ceq_r(x23, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			x24 = x22[1];
			x25 = x22[0];
			x26 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t19 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t20 = splat(1u32);
			let t21 = x24 + t20;
			let t22 = splat(8u32);
			let t23 = t22 * t21;
			let t24 = t19 + t23;
			let t25 = ix_on(live, t24);
			x27 = ld_u64(x16 as *const u8, t25, 1);
			let t26: R<2> = lo(x27);
			let t27 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 1u32);
			let t28 = ix_on(live, t27);
			let t29 = ld_u32(x16 as *const u8, t28, 1);
			let t30 = sx64(t29);
			let t31: R<2> = lo(t26);
			x28 = cat_w(t31, Z2) + t30;
			let t32 = shr64(x27, 32u64 as u32);
			let t33: R<2> = lo(t32);
			let t34 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 2u32);
			let t35 = ix_on(live, t34);
			let t36 = ld_u32(x16 as *const u8, t35, 1);
			let t37 = sx64(t36);
			let t38: R<2> = lo(t33);
			x29 = cat_w(t38, Z2) + t37;
			let t39 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t40 = splat(5u32);
			let t41 = x24 + t40;
			let t42 = t22 * t41;
			let t43 = t39 + t42;
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x16 as *const u8, t44, 1);
			let t46: R<2> = lo(t45);
			x30 = cat_w(lo(t46), Z2);
			let t47 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t48 = splat(2u32);
			let t49 = x24 + t48;
			let t50 = t22 * t49;
			let t51 = t47 + t50;
			let t52 = ix_on(live, t51);
			x31 = ld_u64(x16 as *const u8, t52, 1);
			let t53 = splat64(0i64 as u64);
			x33 = t53;
			let t54 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 3u32);
			let t55 = ix_on(live, t54);
			let t56 = ld_u32(x16 as *const u8, t55, 1);
			x34 = i5544309823fde919(l, lid0, live, x16, t56, x24, x25);
			let t57 = Z2;
			x35 = t57;
			let t58 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 3u32);
			let t59 = words2(t58);
			stj_u32(live, x34, |j| (x16 as *mut u8).add(t59[j] as usize * 1));
			let t60 = i6a166fea354a0ab7(l, lid0, live, x20);
			if !(t60) {
				x32 = x28;
				x33 = i68dc6404d0003d94(l, lid0, live, x16, x34, x24);
			} else {
				x36 = idcfd39f9d63f5e45(l, lid0, live, x17, x16, x26, x22[2], x24);
				let t61 = cne_r(x36, t16);
				let t62 = splat(if x20 == 5u32 { u32::MAX } else { 0 });
				let t63 = t61 & t62;
				let t64 = live & t63;
				if any(&t64) {
					let t65: R<2> = lo(x31);
					i6117ef3f77b5edc8(l, lid0, t64, x17, x36, t65);
				}
				let t66 = ceq_r(x36, t16);
				let t67 = live & t66;
				if any(&t67) {
					let t68: R<2> = lo(x31);
					let t69 = i6894f63751cb6378(l, lid0, t67, x17, x16, x26, x22[2], x24, t68);
					x36 = bsl_r(t67, t69, x36);
				}
				let t70 = i73a7a1d54d197ea5(l, lid0, live, x17, x36, x25);
				let t71 = x36 + t22;
				let t72 = i100028daf032426a(l, lid0, live, x17, 0u32);
				let t73 = splat(8u32.wrapping_mul(t72));
				let t74 = t71 + t73;
				let t75 = splat(20u32);
				let t76 = t74 + t75;
				let t77 = ix_on(live, t76);
				x38 = ld_u32(x17 as *const u8, t77, 1);
				x32 = x28 - x30;
				let t78: R<2> = lo(x38);
				let t79 = cat_w(t78, Z2) - x32;
				let t80 = lt64s(x32, t79);
				let t81 = live & t80;
				if any(&t81) {
					let t82 = i01a7690358b827be(l, lid0, t81, x17, x16, x26, x36, x25, x22[2], x24);
					x38 = bsl_r(t81, t82, x38);
				}
				x39 = x34;
				let mut t83 = live;
				loop {
					let t84 = cne_r(x39, t57);
					t83 = t83 & t84;
					if !any(&t83) { break; }
					let t85: R<4>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = words2(x39);
						let t88 = words2(x24);
						let mut t89 = [0u32; 16];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i323320aff45667e8(l, lid0, x16, t87[j], t88[j]);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t85 = regs4(t89);
					} else {
						t85 = i68dc6404d0003d94(l, lid0, t83, x16, x39, x24);
					}
					x40 = t85;
					let t93 = x39 - t20;
					let t94 = splat(4u32);
					let t95 = t94 * t93;
					let t96 = t95 + t48;
					let t97 = t94 * t96;
					let t98 = splat(384u32);
					let t99 = t98 + t97;
					let t100 = ix_on(t83, t99);
					let t101 = ld_u32(x16 as *const u8, t100, 1);
					let t102 = x39 - t20;
					let t103 = t94 * t102;
					let t104 = t103 + t20;
					let t105 = t94 * t104;
					let t106 = t98 + t105;
					let t107 = ix_on(t83, t106);
					let t108 = ld_u32(x16 as *const u8, t107, 1);
					let t109 = sx64(t108);
					let t110: R<2> = lo(t101);
					x41 = cat_w(t110, Z2) + t109;
					let t111: R<2>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = words2(x39);
						let t114 = words2(x24);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i7332e7bc956a35f8(l, lid0, x16, t113[j], t114[j]);
							t115[j] = t117;
						}
						t111 = regs2(t115);
					} else {
						t111 = ie7cf34ec46e1595b(l, lid0, t83, x16, x39, x24);
					}
					x39 = t111;
					x42 = lt64s(x32, x31);
					let t118 = !x42;
					let t119 = t83 & t118;
					if any(&t119) {
						x43 = t53;
						let t120 = x22[2];
						let t121 = 0i32 != 0;
						let t122 = i84a494c415678a6c(l, lid0, t119, x17, x16, x26, x36, x25, t120, x24, t121, &mut x38, &mut x43);
						let t123: R<2>;
						let t124 = bits(&t119);
						if t124.count_ones() <= 2 {
							let t125 = words2(x25);
							let t126 = words4(x40);
							let t127 = words4(x43);
							let mut t128 = [0u32; 8];
							let mut t129 = t124;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i088676441a878bd2(l, lid0, splat(u32::MAX), t125[j], ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64, ((t127[8 + j] as u64) << 32 | t127[j] as u64) as i64);
								t128[j] = if t130 { u32::MAX } else { 0 };
							}
							t123 = regs2(t128);
						} else {
							t123 = i1a17f54535bbaa2f(l, lid0, t119, x25, x40, x43);
						}
						x42 = bsl_r(t119, t123, x42);
						let t131 = t119 & x42;
						if any(&t131) {
							let t132: R<2>;
							let t133 = bits(&t131);
							if t133.count_ones() <= 2 {
								let t134 = words2(x26);
								let t135 = words2(x22[2]);
								let t136 = words2(x24);
								let t137 = words4(x43);
								let mut t138 = [0u32; 8];
								let mut t139 = t133;
								while t139 != 0 {
									let j = t139.trailing_zeros() as usize;
									t139 &= t139 - 1;
									let t140 = i0e4acd4eb67f5bae(l, lid0, x17, x16, t134[j], t135[j], t136[j], ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64);
									t138[j] = vgetq_lane_u32::<0>(t140[0]);
								}
								t132 = regs2(t138);
							} else {
								let t141 = splat64(x17 as usize as u64);
								t132 = i2b96268a25a3f049(l, lid0, t131, t141, x16, x26, x22[2], x24, x43);
							}
							x44 = t132;
							let t142 = x44 + t22;
							let t143: R<2>;
							let t144 = bits(&t131);
							if t144.count_ones() <= 2 {
								let mut t145 = [0u32; 8];
								let mut t146 = t144;
								while t146 != 0 {
									let j = t146.trailing_zeros() as usize;
									t146 &= t146 - 1;
									let t147 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
									t145[j] = t147;
								}
								t143 = regs2(t145);
							} else {
								let t148 = i100028daf032426a(l, lid0, t131, x17, 0u32);
								t143 = splat(t148);
							}
							let t149 = t143 + t20;
							let t150 = t22 * t149;
							let t151 = t142 + t150;
							let t152 = ix_on(t131, t151);
							let t153 = ld_u32(x17 as *const u8, t152, 1);
							let t154: R<2> = lo(t153);
							let t155 = x29 + cat_w(t154, Z2);
							x29 = bsl_w(t131, t155, x29);
							if6d6d581bbf1a8ec(l, lid0, t131, x17, x44);
							let t156: R<2>;
							let t157 = bits(&t131);
							if t157.count_ones() <= 2 {
								let t158 = words2(x38);
								let mut t159 = [0u32; 8];
								let mut t160 = t157;
								while t160 != 0 {
									let j = t160.trailing_zeros() as usize;
									t160 &= t160 - 1;
									let t161: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t162 = if78b619232f3eb56(l, lid0, x17, t161, t158[j]);
									t159[j] = t162;
								}
								t156 = regs2(t159);
							} else {
								t156 = id3c7a03b4d4750bd(l, lid0, t131, x17, t70.as_ptr() as *const u8, 0u32, x38);
							}
							x38 = bsl_r(t131, t156, x38);
							let t163 = x32 - splat64(1i64 as u64);
							let t164 = x32;
							x32 = bsl_w(t131, t163, x32);
						}
					}
					let t165: R<2>;
					let t166 = bits(&t83);
					if t166.count_ones() <= 2 {
						let t167 = words2(x26);
						let t168 = words2(x22[2]);
						let t169 = words2(x24);
						let t170 = words4(x40);
						let mut t171 = [0u32; 8];
						let mut t172 = t166;
						while t172 != 0 {
							let j = t172.trailing_zeros() as usize;
							t172 &= t172 - 1;
							let t173 = i0e4acd4eb67f5bae(l, lid0, x17, x16, t167[j], t168[j], t169[j], ((t170[8 + j] as u64) << 32 | t170[j] as u64) as i64);
							t171[j] = vgetq_lane_u32::<0>(t173[0]);
						}
						t165 = regs2(t171);
					} else {
						let t174 = splat64(x17 as usize as u64);
						t165 = i2b96268a25a3f049(l, lid0, t83, t174, x16, x26, x22[2], x24, x40);
					}
					x45 = t165;
					let t175 = cne_r(x45, t16);
					let t176 = x42 & t175;
					let t177 = t83 & t176;
					{
						let t178: R<2> = lo(x41);
						let t179 = x45 + t22;
						let t180: R<2>;
						let t181 = bits(&t177);
						if t181.count_ones() <= 2 {
							let mut t182 = [0u32; 8];
							let mut t183 = t181;
							while t183 != 0 {
								let j = t183.trailing_zeros() as usize;
								t183 &= t183 - 1;
								let t184 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t182[j] = t184;
							}
							t180 = regs2(t182);
						} else {
							let t185 = i100028daf032426a(l, lid0, t177, x17, 0u32);
							t180 = splat(t185);
						}
						let t186 = t180 + t20;
						let t187 = t22 * t186;
						let t188 = t179 + t187;
						let t189 = words2(t188);
						stj_u32(t177, t178, |j| (x17 as *mut u8).add(t189[j] as usize * 1));
					}
					let t190 = t83 & !t176;
					if any(&t190) {
						let t191 = t190 & x42;
						if any(&t191) {
							let t192: R<2>;
							let t193 = bits(&t191);
							if t193.count_ones() <= 2 {
								let t194 = words2(x38);
								let t195 = words4(x40);
								let mut t196 = [0u32; 8];
								let mut t197 = t193;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t199 = i2f1932a4ca4a43a2(l, lid0, splat(u32::MAX), x17, t198, t194[j], ((t195[8 + j] as u64) << 32 | t195[j] as u64) as i64);
									t196[j] = t199;
								}
								t192 = regs2(t196);
							} else {
								t192 = i80065aea870f67a3(l, lid0, t191, x17, t70.as_ptr() as *const u8, 0u32, x38, x40);
							}
							x38 = bsl_r(t191, t192, x38);
							let t200: R<2> = lo(x41);
							i3cb5c22d1b40162e(l, lid0, t191, x17, x16, x26, x22[2], x24, x40, t200);
						}
						let t201 = t190 & !x42;
						{
							let t202 = x29 + x41;
							x29 = bsl_w(t201, t202, x29);
						}
					}
					let t203 = t83 & x42;
					{
						let t204 = x32 + splat64(1i64 as u64);
						let t205 = x32;
						x32 = bsl_w(t203, t204, x32);
					}
					let t206 = t83 & live;
				}
				let t207 = x36 + t22;
				let t208 = i100028daf032426a(l, lid0, live, x17, 0u32);
				let t209 = splat(8u32.wrapping_mul(t208));
				let t210 = t207 + t209;
				let t211 = t210 + t75;
				let t212 = words2(t211);
				stj_u32(live, x38, |j| (x17 as *mut u8).add(t212[j] as usize * 1));
				let t213 = eq64(x32, splat64(0i64 as u64));
				let t214 = live & t213;
				if any(&t214) {
					let t215 = eq64(x29, splat64(0i64 as u64));
					let mut t216 = Z2;
					let t217 = t214 & t215;
					let t218 = t214 & !t215;
					{
						t216 = bsl_r(t217, t20, t216);
					}
					{
						t216 = bsl_r(t218, t48, t216);
					}
					x35 = bsl_r(t214, t216, x35);
					i7aac297684e2c5be(l, lid0, t214, x17, x16, x26, x36, x25, x22[2], x24);
					let t219 = ceq_r(x35, t20);
					let t220 = t214 & t219;
					if any(&t220) {
						ic67af58c2a92bd6c(l, lid0, t220, x17, x36);
					}
					let t221 = t214 & !t219;
					{
						let t222 = x36 + t22;
						let t223: R<2>;
						let t224 = bits(&t221);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 8];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t225[j] = t227;
							}
							t223 = regs2(t225);
						} else {
							let t228 = i100028daf032426a(l, lid0, t221, x17, 0u32);
							t223 = splat(t228);
						}
						let t229 = t22 * t223;
						let t230 = t222 + t229;
						let t231 = t230 + t57;
						let t232 = words2(t231);
						stj_u32(t221, t57, |j| (x17 as *mut u8).add(t232[j] as usize * 1));
						let t233: R<2> = lo(x29);
						let t234 = x36 + t22;
						let t235: R<2>;
						let t236 = bits(&t221);
						if t236.count_ones() <= 2 {
							let mut t237 = [0u32; 8];
							let mut t238 = t236;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t237[j] = t239;
							}
							t235 = regs2(t237);
						} else {
							let t240 = i100028daf032426a(l, lid0, t221, x17, 0u32);
							t235 = splat(t240);
						}
						let t241 = t22 * t235;
						let t242 = t234 + t241;
						let t243 = splat(4u32);
						let t244 = t242 + t243;
						let t245 = words2(t244);
						stj_u32(t221, t233, |j| (x17 as *mut u8).add(t245[j] as usize * 1));
					}
				}
				let t246 = live & !t213;
				if any(&t246) {
					x46 = t53;
					x47 = t53;
					let t247 = x22[2];
					let t248 = 1i32 != 0;
					let t249 = i84a494c415678a6c(l, lid0, t246, x17, x16, x26, x36, x25, t247, x24, t248, &mut x38, &mut x46);
					let t250 = x22[2];
					let t251 = 0i32 != 0;
					let t252 = i84a494c415678a6c(l, lid0, t246, x17, x16, x26, x36, x25, t250, x24, t251, &mut x38, &mut x47);
					x33 = bsl_w(t246, x46, x33);
					let t253 = x36 + t22;
					let t254: R<2>;
					let t255 = bits(&t246);
					if t255.count_ones() <= 2 {
						let mut t256 = [0u32; 8];
						let mut t257 = t255;
						while t257 != 0 {
							let j = t257.trailing_zeros() as usize;
							t257 &= t257 - 1;
							let t258 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t256[j] = t258;
						}
						t254 = regs2(t256);
					} else {
						let t259 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t254 = splat(t259);
					}
					let t260 = t22 * t254;
					let t261 = t253 + t260;
					let t262 = t261 + t75;
					let t263 = words2(t262);
					stj_u32(t246, x38, |j| (x17 as *mut u8).add(t263[j] as usize * 1));
					let t264: R<2> = lo(x32);
					let t265 = x36 + t22;
					let t266: R<2>;
					let t267 = bits(&t246);
					if t267.count_ones() <= 2 {
						let mut t268 = [0u32; 8];
						let mut t269 = t267;
						while t269 != 0 {
							let j = t269.trailing_zeros() as usize;
							t269 &= t269 - 1;
							let t270 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t268[j] = t270;
						}
						t266 = regs2(t268);
					} else {
						let t271 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t266 = splat(t271);
					}
					let t272 = t22 * t266;
					let t273 = t265 + t272;
					let t274 = t273 + t57;
					let t275 = words2(t274);
					stj_u32(t246, t264, |j| (x17 as *mut u8).add(t275[j] as usize * 1));
					let t276: R<2> = lo(x29);
					let t277 = x36 + t22;
					let t278: R<2>;
					let t279 = bits(&t246);
					if t279.count_ones() <= 2 {
						let mut t280 = [0u32; 8];
						let mut t281 = t279;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t280[j] = t282;
						}
						t278 = regs2(t280);
					} else {
						let t283 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t278 = splat(t283);
					}
					let t284 = t22 * t278;
					let t285 = t277 + t284;
					let t286 = splat(4u32);
					let t287 = t285 + t286;
					let t288 = words2(t287);
					stj_u32(t246, t276, |j| (x17 as *mut u8).add(t288[j] as usize * 1));
					let t289 = x36 + t22;
					let t290: R<2>;
					let t291 = bits(&t246);
					if t291.count_ones() <= 2 {
						let mut t292 = [0u32; 8];
						let mut t293 = t291;
						while t293 != 0 {
							let j = t293.trailing_zeros() as usize;
							t293 &= t293 - 1;
							let t294 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t292[j] = t294;
						}
						t290 = regs2(t292);
					} else {
						let t295 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t290 = splat(t295);
					}
					let t296 = t22 * t290;
					let t297 = t289 + t296;
					let t298 = splat(32u32);
					let t299 = t297 + t298;
					let t300 = words2(t299);
					stj_u64(t246, x33, |j| (x17 as *mut u8).add(t300[j] as usize * 1));
					let t301 = x36 + t22;
					let t302: R<2>;
					let t303 = bits(&t246);
					if t303.count_ones() <= 2 {
						let mut t304 = [0u32; 8];
						let mut t305 = t303;
						while t305 != 0 {
							let j = t305.trailing_zeros() as usize;
							t305 &= t305 - 1;
							let t306 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t304[j] = t306;
						}
						t302 = regs2(t304);
					} else {
						let t307 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t302 = splat(t307);
					}
					let t308 = t22 * t302;
					let t309 = t301 + t308;
					let t310 = splat(40u32);
					let t311 = t309 + t310;
					let t312 = words2(t311);
					stj_u64(t246, x47, |j| (x17 as *mut u8).add(t312[j] as usize * 1));
					let t313 = x36 + t22;
					let t314: R<2>;
					let t315 = bits(&t246);
					if t315.count_ones() <= 2 {
						let mut t316 = [0u32; 8];
						let mut t317 = t315;
						while t317 != 0 {
							let j = t317.trailing_zeros() as usize;
							t317 &= t317 - 1;
							let t318 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t316[j] = t318;
						}
						t314 = regs2(t316);
					} else {
						let t319 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t314 = splat(t319);
					}
					let t320 = t22 * t314;
					let t321 = t313 + t320;
					let t322 = splat(24u32);
					let t323 = t321 + t322;
					let t324 = ix_on(t246, t323);
					let t325 = ld_u32(x17 as *const u8, t324, 1);
					let t326 = t325 | t20;
					let t327 = x36 + t22;
					let t328: R<2>;
					let t329 = bits(&t246);
					if t329.count_ones() <= 2 {
						let mut t330 = [0u32; 8];
						let mut t331 = t329;
						while t331 != 0 {
							let j = t331.trailing_zeros() as usize;
							t331 &= t331 - 1;
							let t332 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t330[j] = t332;
						}
						t328 = regs2(t330);
					} else {
						let t333 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t328 = splat(t333);
					}
					let t334 = t22 * t328;
					let t335 = t327 + t334;
					let t336 = t335 + t322;
					let t337 = words2(t336);
					stj_u32(t246, t326, |j| (x17 as *mut u8).add(t337[j] as usize * 1));
				}
			}
			let t338: R<2> = lo(x32);
			let t339: R<2> = lo(x29);
			let t340: R<2> = lo(t339);
			let t341 = shl64(cat_w(t340, Z2), 32u64 as u32);
			let t342: R<2> = lo(t338);
			let t343 = cat_w(t342, Z2) | t341;
			let t344 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t345 = splat(6u32);
			let t346 = x24 + t345;
			let t347 = t22 * t346;
			let t348 = t344 + t347;
			let t349 = words2(t348);
			stj_u64(live, t343, |j| (x16 as *mut u8).add(t349[j] as usize * 1));
			let t350 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t351 = splat(7u32);
			let t352 = x24 + t351;
			let t353 = t22 * t352;
			let t354 = t350 + t353;
			let t355 = words2(t354);
			stj_u64(live, x33, |j| (x16 as *mut u8).add(t355[j] as usize * 1));
			let t356 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t357 = x24 + t22;
			let t358 = t22 * t357;
			let t359 = t356 + t358;
			let t360 = cat_w(lo(x35), Z2);
			let t361 = words2(t359);
			stj_u64(live, t360, |j| (x16 as *mut u8).add(t361[j] as usize * 1));
		}
	}
}

/// `hp_push`.
#[inline(never)]
pub(super) unsafe fn i80065aea870f67a3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = x2;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 8);
	let t3 = splat(8u32);
	let t4 = t3 * x4;
	let t5 = t2 + t4;
	let t6 = words2(t5);
	stj_u64(live, x3, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
	let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(x4[r], vdupq_n_u32(1u32))));
	let t8 = splat(1u32);
	let t9 = ceq_r(t7, t8);
	let t10 = live & t9;
	if any(&t10) {
		let t11 = ix_on(t10, t0);
		let t12 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t11, 8);
		let t13 = ix_on(t10, t0);
		let t14 = ld_u32(x1b as *const u8, t13, 8);
		let t15 = x4 - t8;
		let t16 = t3 * t15;
		let t17 = t14 + t16;
		let t18 = ix_on(t10, t17);
		let t19 = ld_u64(x0 as *const u8, t18, 1);
		let t20: R<2>;
		let t21 = bits(&t10);
		if t21.count_ones() <= 2 {
			let t22 = words2(t12);
			let t23 = words4(x3);
			let t24 = words4(t19);
			let mut t25 = [0u32; 8];
			let mut t26 = t21;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i088676441a878bd2(l, lid0, splat(u32::MAX), t22[j], ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64);
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t20 = regs2(t25);
		} else {
			t20 = i1a17f54535bbaa2f(l, lid0, t10, t12, x3, t19);
		}
		let t28 = t10 & t20;
		if any(&t28) {
			let t29 = x4 - t8;
			let t30 = bits(&t28);
			if t30.count_ones() <= 2 {
				let t31 = words2(x4);
				let t32 = words2(t29);
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					ifdceafa231460336(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t31[j], t32[j]);
				}
			} else {
				i27f3d0f591f912af(l, lid0, t28, x0, x1b, x1i, x4, t29);
			}
			let t34 = x4 - t8;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let t36 = words2(t34);
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					i69855e6137e9a64f(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t36[j]);
				}
			} else {
				ibd95189914c12346(l, lid0, t28, x0, x1b, x1i, t34);
			}
		}
		let t38 = t10 & !t20;
		if any(&t38) {
			let t39 = bits(&t38);
			if t39.count_ones() <= 2 {
				let t40 = words2(x4);
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					ia5a734c5f4c39eac(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t40[j]);
				}
			} else {
				idff8e64316dfccf5(l, lid0, t38, x0, x1b, x1i, x4);
			}
		}
	}
	let t42 = live & !t9;
	if any(&t42) {
		let t43 = Z2;
		let t44 = cgt_r(x4, t43);
		let t45 = t42 & t44;
		if any(&t45) {
			let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32(-1))));
			let t47 = t46 - t8;
			let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32(-1))));
			let t49 = splat(2u32);
			x5 = t49 * t48;
			let t50 = ix_on(t45, t0);
			let t51 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t50, 8);
			let t52 = ix_on(t45, t0);
			let t53 = ld_u32(x1b as *const u8, t52, 8);
			let t54 = t3 * x5;
			let t55 = t53 + t54;
			let t56 = ix_on(t45, t55);
			let t57 = ld_u64(x0 as *const u8, t56, 1);
			let t58: R<2>;
			let t59 = bits(&t45);
			if t59.count_ones() <= 2 {
				let t60 = words2(t51);
				let t61 = words4(x3);
				let t62 = words4(t57);
				let mut t63 = [0u32; 8];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i088676441a878bd2(l, lid0, splat(u32::MAX), t60[j], ((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64, ((t62[8 + j] as u64) << 32 | t62[j] as u64) as i64);
					t63[j] = if t65 { u32::MAX } else { 0 };
				}
				t58 = regs2(t63);
			} else {
				t58 = i1a17f54535bbaa2f(l, lid0, t45, t51, x3, t57);
			}
			let t66 = t45 & t58;
			if any(&t66) {
				let t67 = bits(&t66);
				if t67.count_ones() <= 2 {
					let t68 = words2(x4);
					let mut t69 = t67;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						i69855e6137e9a64f(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t68[j]);
					}
				} else {
					ibd95189914c12346(l, lid0, t66, x0, x1b, x1i, x4);
				}
			}
			let t70 = t45 & !t58;
			if any(&t70) {
				let t71 = ix_on(t70, t0);
				let t72 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t71, 8);
				let t73 = ix_on(t70, t0);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75 = x5 + t8;
				let t76 = t3 * t75;
				let t77 = t74 + t76;
				let t78 = ix_on(t70, t77);
				let t79 = ld_u64(x0 as *const u8, t78, 1);
				let t80: R<2>;
				let t81 = bits(&t70);
				if t81.count_ones() <= 2 {
					let t82 = words2(t72);
					let t83 = words4(t79);
					let t84 = words4(x3);
					let mut t85 = [0u32; 8];
					let mut t86 = t81;
					while t86 != 0 {
						let j = t86.trailing_zeros() as usize;
						t86 &= t86 - 1;
						let t87 = i088676441a878bd2(l, lid0, splat(u32::MAX), t82[j], ((t83[8 + j] as u64) << 32 | t83[j] as u64) as i64, ((t84[8 + j] as u64) << 32 | t84[j] as u64) as i64);
						t85[j] = if t87 { u32::MAX } else { 0 };
					}
					t80 = regs2(t85);
				} else {
					t80 = i1a17f54535bbaa2f(l, lid0, t70, t72, t79, x3);
				}
				let t88 = t70 & t80;
				if any(&t88) {
					let t89 = bits(&t88);
					if t89.count_ones() <= 2 {
						let t90 = words2(x4);
						let mut t91 = t89;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							ia5a734c5f4c39eac(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t90[j]);
						}
					} else {
						idff8e64316dfccf5(l, lid0, t88, x0, x1b, x1i, x4);
					}
				}
			}
		}
	}
	res = x2 + t8;
	return res;
}

/// `work_of`.
pub(super) unsafe fn i8011cc25480912c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_60 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `wv_levelled`.
pub(super) unsafe fn i8012ae76150c141c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5 = splat(8u32);
	let t6 = t4 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = Z2;
	res = cne_r(t9, t10);
	return res;
}

/// `wv_put`.
pub(super) unsafe fn i801f0b8e448c8dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = if736152a29a6eb13(l, lid0, live, x0);
	x8 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = i42df9b8a8d868343(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `sk_register`.
pub(super) unsafe fn i8023114378e37f59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3 = x1 * t2;
		let t4 = splat(x2);
		let t5 = t3 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z2;
		let t11 = words2(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z2;
		let t13 = cgt_r(t10, t12);
		let t14 = t0 & t13;
		{
			let t15 = splat((x2 as u8) as u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		let t16 = t0 & live;
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `ch_pv_key`.
pub(super) unsafe fn i808c742637b2f003(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut R<4>, x5: &mut R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
		let t6: R<4>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words2(t5);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				let t13: u64 = t12 as u64;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t6 = regs4(t10);
		} else {
			t6 = i1e933406717761bf(l, lid0, t2, x1, t5);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t2, t6, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		let t14 = splat64(((-2i32) as i64) as u64);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(t2, t14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		live = live & !t2;
	}
	if any(&live) {
		let t15 = i13051206617fb895(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t15, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		let t16 = i01879d3765351561(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
	}
}

/// `sk_register`.
pub(super) unsafe fn i80c36ebfa4a2e5c8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `sk_log2_q30`.
pub(super) unsafe fn i80d8433f1d113168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x0i);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z2);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i0cfeab65699c236e(l, lid0, live, t2);
	let t4: R<2> = lo(t3);
	x1 = splat64(63u64) - cat_w(t4, Z2);
	let t5: R<2> = lo(x0i);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z2);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<2> = lo(x1);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12 = live & t11;
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = bsl_w(t12, t13, x2);
			let t14 = x3 | splat64(1u64);
			x3 = bsl_w(t12, t14, x3);
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
}

/// `ranged_get`.
pub(super) unsafe fn i80d994ca27dbd6c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = live & t17;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23: R<4>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = words4(t22);
			let t26 = words2(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = regs4(t27);
		} else {
			t23 = i9429ea1a8ac414d9(l, lid0, t18, t22, x6);
		}
		res = bsl_w(t18, t23, res);
		live = live & !t18;
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32 = t31 * x5;
		let t33 = splat(64u32);
		let t34 = t32 * t33;
		let t35: R<2> = lo(t34);
		let t36 = x4 + cat_w(t35, Z2);
		let t37: R<4>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words4(t36);
			let t40 = words2(x6);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t37 = regs4(t41);
		} else {
			t37 = i9429ea1a8ac414d9(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45 = t31 * x5;
		let t46 = t45 + t16;
		let t47 = t46 * t33;
		let t48: R<2> = lo(t47);
		let t49 = x4 + cat_w(t48, Z2);
		let t50: R<4>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = words4(t49);
			let t53 = words2(x6);
			let mut t54 = [0u32; 16];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[8 + j] = (t57 >> 32) as u32;
			}
			t50 = regs4(t54);
		} else {
			t50 = i9429ea1a8ac414d9(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<2> = lo(t60);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = bsl_w(live, t63, res);
		live = live & !live;
	}
	res
}

/// `st_col`.
#[inline]
pub(super) unsafe fn i810d499c41928af9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i813e3ae44051dae3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t0.as_ptr().add(0)), vld1q_u32(t0.as_ptr().add(4))]);
	return res;
}

/// `scan_gather`.
pub(super) unsafe fn i81449de98578a493(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg8: *const u8) -> u64 {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14_0, mut x14_4] = [Z2; 3];
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x9 = 0u32;
	let t0 = splat(x4);
	x10 = ie582e0d07ffefe09(l, lid0, live, t0, x6, arg8);
	x11 = ie582e0d07ffefe09(l, lid0, live, x3, x6, arg8);
	loop {
		let mut t1: bool = x9 < x7;
		if t1 {
			t1 = x10 < x11;
		}
		if !t1 { break; }
		x12 = x6.wrapping_add(x10);
		let t2 = iota(x12);
		let t3 = clt_r(t2, x3);
		let t4 = live & t3;
		let mut t5: R<2> = t3;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let t8 = words2(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = id24ae86ab81fe725(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t9);
			} else {
				t6 = icd652ada8d801c58(l, lid0, t4, x0, x1, x2, t2);
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x13 = t5;
		let mut t12 = Z2;
		let t13 = live & x13;
		let t14 = live & !x13;
		{
			let t15 = splat(1u32);
			t12 = bsl_r(t13, t15, t12);
		}
		{
			let t16 = Z2;
			t12 = bsl_r(t14, t16, t12);
		}
		let t17 = i0f499d605d2cc203(l, lid0, live, t12, x6, x7, arg8);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		x14_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t19, 8);
		let t20 = ix_on(live, t18);
		x14_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t20, 8);
		let t21 = splat(x9);
		let t22 = t21 + x14_0;
		let t23 = splat(x7);
		let t24 = clt_r(t22, t23);
		let t25 = x13 & t24;
		let t26 = live & t25;
		{
			let t27 = splat(x9);
			let t28 = t27 + x14_0;
			let t29 = words2(t28);
			stj_u32(t26, t2, |j| (x5 as *mut u32).add(t29[j] as usize) as *mut u8);
		}
		let t30 = splat(x9);
		let t31 = t30 + x14_0;
		let t32 = splat(x7);
		let t33 = cge_r(t31, t32);
		let t34 = x13 & t33;
		let mut t35 = Z2;
		let t36 = live & t34;
		let t37 = live & !t34;
		{
			t35 = bsl_r(t36, t2, t35);
		}
		{
			let t38 = splat(4294967295u32);
			t35 = bsl_r(t37, t38, t35);
		}
		x15 = i2e0b654f51d69200(l, lid0, live, t35, x6, x7, arg8);
		let t39: u32;
		if ((x15) != (4294967295u32)) {
			t39 = x15;
		} else {
			let t40: u32;
			if (((x10).wrapping_add(x7)) < (x11)) {
				t40 = x10.wrapping_add(x7);
			} else {
				t40 = x11;
			}
			t39 = t40;
		}
		let t41 = splat(t39);
		x10 = ie582e0d07ffefe09(l, lid0, live, t41, x6, arg8);
		let t42 = splat(x9);
		let t43 = t42 + x14_4;
		let t44 = splat(x7);
		let t45 = clt_r(t43, t44);
		let mut t46 = Z2;
		let t47 = live & t45;
		let t48 = live & !t45;
		{
			let t49 = splat(x9);
			let t50 = t49 + x14_4;
			t46 = bsl_r(t47, t50, t46);
		}
		{
			let t51 = splat(x7);
			t46 = bsl_r(t48, t51, t46);
		}
		x9 = ie582e0d07ffefe09(l, lid0, live, t46, x6, arg8);
	}
	i07563fa947a53de0(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `ord_passes`.
pub(super) unsafe fn i81a1ec6efbb41758(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `wv_xsame`.
pub(super) unsafe fn i81ae8abd0d6e722c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>, x12: u32, x13: u32) -> R<2> {
	let mut x14: [R<2>; 6] = [Z2; 6];
	let mut x17: u32 = 0;
	let [mut x15, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i319e2496cfc316f5(l, lid0, live, x1, x4, x6, x11, x12, x13, &mut x14);
	let t1 = !t0;
	let t2 = cne_r(x14[4], x10);
	let t3 = t1 | t2;
	let t4 = cne_r(x14[1], x9);
	let t5 = t3 | t4;
	let t6 = live & t5;
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8: R<2>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = words2(x11);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t10[j], 0u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x6 as usize as u64);
			let t15 = Z2;
			t8 = i3440cf059c1b5924(l, lid0, live, t14, x11, t15);
		}
		let t16 = ix_on(live, t8);
		let t17 = ld_u32(x6 as *const u8, t16, 1);
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = words2(t17);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x1, t20[j], x12);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			let t25 = splat(x12);
			t18 = iff65a2ae1240dfca(l, lid0, live, t24, t17, t25);
		}
		x15 = t18;
		x16 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x17 = 0u32;
		let mut t26 = live;
		loop {
			let t27 = splat(x17);
			let t28 = clt_r(t27, x9);
			let t29 = t28 & x16;
			t26 = t26 & t29;
			if !any(&t26) { break; }
			let t30 = splat(x17);
			let t31 = i5a56a779ac29f622(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t30);
			let t32 = splat(x17);
			let t33 = i5a56a779ac29f622(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x11, x15, t32);
			let t34 = eq64(t31, t33);
			x16 = bsl_r(t26, t34, x16);
			let t35 = t26 & live;
			let t36 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		res = bsl_r(live, x16, res);
		live = live & !live;
	}
	res
}

/// `member_kills_n`.
pub(super) unsafe fn i81b359a77dc94dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i75e0822080ef6781(l, lid0, live, a3);
		let t2 = i155e2e3d3c310fd2(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i81d4b4ae07135b6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = iac9fa283c5a82b22(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `wv_ekey`.
pub(super) unsafe fn i81d8960259701768(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = splat(x5);
		let t6 = id3419d8a2dee6abb(l, lid0, t3, x0b, x0i, x1, t5);
		t2 = bsl_w(t3, t6, t2);
	}
	if any(&t4) {
		let t7 = iota(x0i);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u64(x0b as *const u8, t8, 120);
		let t10 = ix_on(t4, t7);
		let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 120);
		let t12 = splat(x5);
		let t13 = i475c2383d8ba51d9(l, lid0, t4, t9, t11, x2, x3, x4, t12);
		t2 = bsl_w(t4, t13, t2);
	}
	res = t2;
	return res;
}

/// `consolidate_segments_inner`.
pub(super) unsafe fn i8202dff7d8dd47fa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i205e1cb4f68ef3ae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `wv_map_entry`.
pub(super) unsafe fn i82406cde936e562f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z2;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = t0 & t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x8;
		let t6 = splat(328u32);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x10, t9);
		let t11 = t2 & t10;
		{
			res = bsl_r(t11, t9, res);
			live = live & !t11;
		}
		let t12 = t2 & live;
		if any(&t12) {
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t14 = splat(7u32);
			let t15 = t13 & t14;
			let t16 = ceq_r(t15, x3);
			let t17 = t12 & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19 = i202df4bc7b3c5f37(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = bsl_r(t17, t19, t18);
			}
			let t20 = t12 & t18;
			{
				res = bsl_r(t20, x10, res);
				live = live & !t20;
			}
			let t21 = t12 & live;
			if any(&t21) {
				let t22 = splat(1u32);
				let t23 = x8 + t22;
				let t24 = splat(x7);
				x8 = t23 & t24;
			}
		}
		let t25 = t2 & live;
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t27 = Z2;
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `runs_slot`.
#[inline]
pub(super) unsafe fn i82bd232b6bfb46f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(608usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i82d5e9f9a24ae36f(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i8e2182a05471c889(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i82f47eb9807485e2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x4 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let t13 = t12 & live;
	if any(&t13) {
		let t14 = t0 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u64(t17, live, x3);
	} else {
		let t18: R<2> = lo(x3);
		let t19 = splat(4u32);
		let t20 = t19 * x1;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23 = x0 + t22;
		sta_u32(t23, live, t18);
	}
}

/// `wv_px_first`.
pub(super) unsafe fn i82fab63c310d2a14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i41c38be3e37bfd23(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = i41c38be3e37bfd23(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i5360d3009e6c665d(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = ic4722b9aa74024dd(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i4fbac0142d7a0b01(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = i4fbac0142d7a0b01(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30 = ceq_r(t24, t29);
			let t31 = t18 & t30;
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = live & !t31;
			}
			let t33 = t18 & live;
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t35 = t0 & live;
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `clif_t_hop`.
pub(super) unsafe fn i82fb0a6a0a57f8c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i831563435a69735f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iff24b5ab0e9fa887(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i83c91bf0d058a1d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `wv_head_col`.
pub(super) unsafe fn i83f63a50e0510c0c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>) -> R<4> {
    let a0: *const u8 = (x5.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i4d09d2c046d1e3a3(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat64(x4 as usize as u64);
		let t9 = if03b506574829c4e(l, lid0, t7, arg0, x1, t8, x6, x7, x5);
		let t10: R<2>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = words2(x8);
			let t13 = words2(x9);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], t13[j]);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = ia1359a0fdae0f49b(l, lid0, t7, x8, x9);
		}
		let t17 = ia1503ae2615a1a87(l, lid0, t7, t9.as_ptr(), t10);
		res = bsl_w(t7, t17, res);
		live = live & !t7;
	}
	if any(&live) {
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = words2(x7);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t20[j], 1u32);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x6 as usize as u64);
			let t25 = splat(1u32);
			t18 = i3440cf059c1b5924(l, lid0, live, t24, x7, t25);
		}
		let t26 = ix_on(live, t18);
		x10 = ld_u32(x6 as *const u8, t26, 1);
		let t27 = i6c1d39899fb75aec(l, lid0, live, arg0, x2, x10, x3, a0);
		let t28: R<4>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words2(x10);
			let mut t31 = [0u32; 16];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t30[j]);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[8 + j] = (t34 >> 32) as u32;
			}
			t28 = regs4(t31);
		} else {
			t28 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = words2(x8);
			let t38 = words2(x9);
			let mut t39 = [0u32; 8];
			let mut t40 = t36;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i810d499c41928af9(l, lid0, splat(u32::MAX), t37[j], t38[j]);
				t39[j] = t41;
			}
			t35 = regs2(t39);
		} else {
			t35 = ia1359a0fdae0f49b(l, lid0, live, x8, x9);
		}
		let t42: R<4>;
		let t43 = bits(&live);
		if t43.count_ones() <= 2 {
			let t44 = words4(t28);
			let t45 = words2(x7);
			let t46 = words2(t35);
			let mut t47 = [0u32; 16];
			let mut t48 = t43;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = ia5f98582ec483adc(l, lid0, splat(u32::MAX), x1, t27.as_ptr(), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x6, t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t49[0]);
				t47[8 + j] = vgetq_lane_u32::<0>(t49[2]);
			}
			t42 = regs4(t47);
		} else {
			let t50 = splat64(t27.as_ptr() as usize as u64);
			t42 = if5a4be2c0427eaed(l, lid0, live, x1, t50, t28, x6, x7, t35);
		}
		res = bsl_w(live, t42, res);
		live = live & !live;
	}
	res
}

/// `ch_round_chain`.
pub(super) unsafe fn i8415319a3276d0df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x3.wrapping_add(48u32).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 == x5;
	if !t0 {
		t0 = i4ad3bd43ee4dd093(l, lid0, live, x0, x1, x2, x4, x5);
	}
	res = t0;
	return res;
}

/// `wv_holds_key`.
#[inline(never)]
pub(super) unsafe fn i8452364eabd8833b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x7 = [[0u8; 208]; 8];
	let mut x10: u32 = 0;
	let [mut x6, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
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
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 120);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13;
			}
			t7 = regs2(t11);
		} else {
			t7 = icbe997ebadc373c4(l, lid0, live, t6, x1);
		}
		let t14 = splat(1u32);
		x6 = t7 - t14;
		let t15 = ix_on(live, t4);
		let t16 = ld_u64(x0b as *const u8, t15, 120);
		let t17 = i4adc73ec7020fc0b(l, lid0, live, t16, x3);
		let t18 = words2(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::copy(((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t19 = splat(2u32);
		let t20 = clt_r(x6, t19);
		let mut t21 = Z2;
		let t22 = live & t20;
		let t23 = live & !t20;
		{
			t21 = bsl_r(t22, x6, t21);
		}
		{
			t21 = bsl_r(t23, t19, t21);
		}
		let t24 = iota(0u32);
		let t25 = words2(t24);
		stj_u32(live, t21, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t25[j] as usize * 208));
		let t26 = ix_on(live, t4);
		let t27 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t26, 120);
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = t34;
			}
			t28 = regs2(t32);
		} else {
			let t35 = Z2;
			t28 = i193d88961943e24a(l, lid0, live, t27, x2, t35);
		}
		let t36 = cgt_r(x6, t14);
		let mut t37 = Z2;
		let t38 = live & t36;
		let t39 = live & !t36;
		if any(&t38) {
			let t40 = ix_on(t38, t4);
			let t41 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t40, 120);
			let t42: R<2>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = words4(t41);
				let t45 = words2(x2);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
					t46[j] = t48;
				}
				t42 = regs2(t46);
			} else {
				t42 = i193d88961943e24a(l, lid0, t38, t41, x2, t14);
			}
			t37 = bsl_r(t38, t42, t37);
		}
		{
			let t49 = Z2;
			t37 = bsl_r(t39, t49, t37);
		}
		let t50: R<2> = lo(t37);
		let t51 = shl64(cat_w(t50, Z2), 4u64 as u32);
		let t52: R<2> = lo(t28);
		let t53 = cat_w(t52, Z2) | t51;
		let t54 = words2(t24);
		stj_u64(live, t53, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t54[j] as usize * 208));
		let t55 = Z2;
		let t56 = cgt_r(x6, t55);
		let mut t57 = Z4;
		let t58 = live & t56;
		let t59 = live & !t56;
		if any(&t58) {
			let t60 = i75046964538a1f62(l, lid0, t58, x0b, x0i, x1, x2, x4, x5, 0u32);
			t57 = bsl_w(t58, t60, t57);
		}
		{
			let t61 = splat64(0i64 as u64);
			t57 = bsl_w(t59, t61, t57);
		}
		let t62 = words2(t24);
		stj_u64(live, t57, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t62[j] as usize * 208));
		let t63 = cgt_r(x6, t14);
		let mut t64 = Z4;
		let t65 = live & t63;
		let t66 = live & !t63;
		if any(&t65) {
			let t67 = i75046964538a1f62(l, lid0, t65, x0b, x0i, x1, x2, x4, x5, 1u32);
			t64 = bsl_w(t65, t67, t64);
		}
		{
			let t68 = splat64(0i64 as u64);
			t64 = bsl_w(t66, t68, t64);
		}
		let t69 = words2(t24);
		stj_u64(live, t64, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t69[j] as usize * 208));
		x8 = i57f635dfcafdb72d(l, lid0, live, x7.as_mut_ptr() as *const u8, 0u32);
		let mut t70 = live;
		loop {
			let t71 = cne_r(x8, t0);
			t70 = t70 & t71;
			if !any(&t70) { break; }
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 2u32;
			let mut t72 = t70;
			loop {
				let t73 = splat(x10);
				let t74 = clt_r(t73, x6);
				let t75 = t74 & x9;
				t72 = t72 & t75;
				if !any(&t72) { break; }
				let t76 = ix_on(t72, t4);
				let t77 = ld_u64(x0b as *const u8, t76, 120);
				let t78 = ix_on(t72, t4);
				let t79 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t78, 120);
				let t80 = splat(x10);
				let t81 = iea76f0c8991c66be(l, lid0, t72, t77, t79, x2, x3, x8, t80);
				let t82 = i75046964538a1f62(l, lid0, t72, x0b, x0i, x1, x2, x4, x5, x10);
				let t83 = eq64(t81, t82);
				x9 = bsl_r(t72, t83, x9);
				let t84 = t72 & live;
				let t85 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t86 = t70 & x9;
			{
				let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t86, t87, res);
				live = live & !t86;
			}
			let t88 = t70 & live;
			x8 = i57f635dfcafdb72d(l, lid0, t88, x7.as_mut_ptr() as *const u8, 0u32);
			t70 = t70 & live;
		}
		if any(&live) {
			let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t89, res);
			live = live & !live;
		}
	}
	res
}

/// `enc_first_field`.
#[inline]
pub(super) unsafe fn i84708bc6268f454b(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u64).wrapping_mul(64u64).checked_div(x1 as u64).unwrap_or(0) as u32;
	return res;
}

/// `wn_live_end`.
#[inline(never)]
pub(super) unsafe fn i84a494c415678a6c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: bool, x8: &mut R<2>, x9: &mut R<4>) -> R<2> {
	let mut x10: u64 = 0;
	let mut x12 = Z2;
	let mut x11 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i73a7a1d54d197ea5(l, lid0, live, x0, x3, x4);
	let mut t1 = live;
	loop {
		let t2 = Z2;
		let t3 = cgt_r((*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0], t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4: R<4>;
		if x7 {
			let t5 = iota(0u32);
			let t6 = ix_on(t1, t5);
			let t7 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t6, 8);
			let t8 = t7 + t2;
			let t9 = ix_on(t1, t8);
			t4 = ld_u64(x0 as *const u8, t9, 1);
		} else {
			let t10 = iota(0u32);
			let t11 = ix_on(t1, t10);
			let t12 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t11, 8);
			let t13 = splat(1u32);
			let t14 = cgt_r((*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0], t13);
			let mut t15 = Z2;
			let t16 = t1 & t14;
			let t17 = t1 & !t14;
			{
				t15 = bsl_r(t16, t13, t15);
			}
			{
				t15 = bsl_r(t17, t2, t15);
			}
			let t18 = splat(8u32);
			let t19 = t18 * t15;
			let t20 = t12 + t19;
			let t21 = ix_on(t1, t20);
			t4 = ld_u64(x0 as *const u8, t21, 1);
		}
		x11 = t4;
		let t22: R<2>;
		let t23 = bits(&t1);
		if t23.count_ones() <= 2 {
			let t24 = words2(x2);
			let t25 = words2(x5);
			let t26 = words2(x6);
			let t27 = words4(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i0e4acd4eb67f5bae(l, lid0, x0, x1, t24[j], t25[j], t26[j], ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs2(t28);
		} else {
			let t31 = splat64(x0 as usize as u64);
			t22 = i2b96268a25a3f049(l, lid0, t1, t31, x1, x2, x5, x6, x11);
		}
		x12 = t22;
		let t32 = splat(8u32);
		let t33 = x12 + t32;
		let t34: R<2>;
		let t35 = bits(&t1);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 0u32);
				t36[j] = t38;
			}
			t34 = regs2(t36);
		} else {
			let t39 = i100028daf032426a(l, lid0, t1, x0, 0u32);
			t34 = splat(t39);
		}
		let t40 = splat(1u32);
		let t41 = t34 + t40;
		let t42 = t32 * t41;
		let t43 = t33 + t42;
		let t44 = ix_on(t1, t43);
		let t45 = ld_u32(x0 as *const u8, t44, 1);
		let t46 = cgt_r(t45, t2);
		let t47 = t1 & t46;
		if any(&t47) {
			(*(core::ptr::addr_of_mut!(*x9) as *mut [R<4>; 1]))[0] = bsl_w(t47, x11, (*(core::ptr::addr_of_mut!(*x9) as *mut [R<4>; 1]))[0]);
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t47, t48, res);
			live = live & !t47;
		}
		let t49 = t1 & live;
		if any(&t49) {
			if6d6d581bbf1a8ec(l, lid0, t49, x0, x12);
			let t50: R<2>;
			if x7 {
				let t51: R<2>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words2((*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
						let t57 = i37794388f244ad49(l, lid0, splat(u32::MAX), x0, t56, t53[j]);
						t54[j] = t57;
					}
					t51 = regs2(t54);
				} else {
					t51 = i75f2702f3a48ee43(l, lid0, t49, x0, t0.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
				}
				t50 = t51;
			} else {
				let t58: R<2>;
				let t59 = bits(&t49);
				if t59.count_ones() <= 2 {
					let t60 = words2((*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
					let mut t61 = [0u32; 8];
					let mut t62 = t59;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
						let t64 = if78b619232f3eb56(l, lid0, x0, t63, t60[j]);
						t61[j] = t64;
					}
					t58 = regs2(t61);
				} else {
					t58 = id3c7a03b4d4750bd(l, lid0, t49, x0, t0.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
				}
				t50 = t58;
			}
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(t49, t50, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
		}
		t1 = t1 & live;
	}
	if any(&live) {
		let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t65, res);
		live = live & !live;
	}
	res
}

/// `intern_made_hash_items_inner`.
pub(super) unsafe fn i84a944545b0bd9e0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6de3f7c1bbefd496(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6de3f7c1bbefd496(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_relation`.
pub(super) unsafe fn i84d31ea10e7221d1(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x1, 7u32);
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
		let t6 = ide7203f96e6b3b64(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn i84e7df788385757b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>) -> R<2> {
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
		x5 = ie0560e2764323d37(l, lid0, t0, x1, x2, t3);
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

/// `atoms_end`.
pub(super) unsafe fn i85189773dee835a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2 = t1 * x1;
	let t3 = splat(t0);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i851c09288cf0ff52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	loop {
		let t4 = clt_r(x4, x5);
		let t5 = t4 & live;
		if !any(&t5) { break; }
		let t6 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-1))));
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12 = clt_r(t11, x1);
		let t13 = t12 & live;
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = x6 + t14;
		} else {
			x5 = x6;
		}
	}
	let t15 = clt_r(x4, x2);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t15 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = bsl_w(t24, t29, t23);
	}
	{
		let t30 = splat64(0u64);
		t23 = bsl_w(t25, t30, t23);
	}
	res = t23;
	return res;
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn i851cadab31e49571(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie002853f2fa487ed(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie002853f2fa487ed(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_count_before`.
pub(super) unsafe fn i851e9d3568c214b0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x1 as usize as u64);
	x6 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	x7 = i085c362a2c90aa67(l, lid0, live, arg0, x2, x3, x4, x6);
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
		let t8 = ib22974c45b223b2c(l, lid0, t5, t7, x6, x7, x4);
		t3 = bsl_w(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `wv_xemit`.
pub(super) unsafe fn i855e1c2692ab0c5d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1 = live & t0;
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 120);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 120);
		let t7 = x5 + x6;
		let t8 = ix_on(t1, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 120);
		let t10: R<2>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = ic0feac778f5355a9(l, lid0, t1, t9, x1);
		}
		let t17 = bits(&t1);
		if t17.count_ones() <= 2 {
			let t18 = words4(t4);
			let t19 = words2(t6);
			let t20 = words4(x4);
			let t21 = words2(t7);
			let t22 = words2(x3);
			let t23 = words2(t10);
			let t24 = words2(x2);
			let mut t25 = t17;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j] as i32, t23[j], t24[j]);
			}
		} else {
			i3256699002eb6545(l, lid0, t1, t4, t6, x4, t7, x3, t10, x2);
		}
	}
	let t26 = splat(1u32);
	res = x6 + t26;
	return res;
}

/// `ic_get`.
pub(super) unsafe fn i858d8ff0e83197a8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i4d701c88fb99c125(l, lid0, live, x0);
		let t1 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t2 = i2227fffacd1c5c72(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = ia8b423c11546ccb5(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i4d701c88fb99c125(l, lid0, live, x0);
		let t5 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t6 = i2227fffacd1c5c72(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i4d701c88fb99c125(l, lid0, live, x0);
			let t9 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
			t7 = i2227fffacd1c5c72(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = i65def697ce86e620(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = i29b115a976c7bf8e(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = ic5274842bcb4f6c2(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		x13 = i2227fffacd1c5c72(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
		x14 = i2227fffacd1c5c72(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i4d701c88fb99c125(l, lid0, live, x0);
		let t15 = i7f6e73bf88b6e7ad(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i2227fffacd1c5c72(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i4d701c88fb99c125(l, lid0, live, x0);
	let t18 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
	x17 = i2227fffacd1c5c72(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = i29b115a976c7bf8e(l, lid0, live, x0);
	let t20 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
	let t21 = i2227fffacd1c5c72(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i85a42443cdd6af6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ia684d7ad60807054(l, lid0, live, x0, x1, x2);
	let t1 = i65a42414a609f36e(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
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

