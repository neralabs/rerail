//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn ie6286eaa0235c1af(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [Z8; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [Z16; 217];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = Z8;
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w(lo(x4), Z8);
	let t2 = x0 + x3;
	x6 = lda_u32(t2, live);
	let t3 = x3 + splat64(4u64);
	let t4 = x0 + t3;
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), Z8);
	let t5 = x3 + splat64(24u64);
	let t6 = x0 + t5;
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: R<8> = lo(x7);
	let t8 = splat(63u32);
	let t9 = t7 & t8;
	let t10: R<8> = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = x29 + splat64(18446744073709551615u64);
	let t11 = ge64(x7, splat64(64u64));
	x31 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
	x32 = 18446744073709551615u64;
	let t12 = splat(0i32 as u32);
	let t13 = cne_r(x31, t12);
	let mut t14 = Z16;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t19 = cne_r(x33, t12);
	let t20 = t19 & live;
	if any(&t20) {
		x34 = x8;
		x10 = x34;
	} else {
		let t21 = x3 + splat64(48u64);
		let t22 = x0 + t21;
		x35 = lda_u32(t22, live);
		x36 = sx64(x35);
		x37 = x3 + splat64(48u64);
		x38 = x37 & splat64(18446744073709551608u64);
		x39 = x36 * splat64(8u64);
		x11 = x38 + x39;
		let t23 = splat(1u32);
		let t24 = ceq_r(x6, t23);
		x40 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r])));
		let t25 = cne_r(x40, t12);
		let t26 = t25 & live;
		if any(&t26) {
			x41 = x5 * x7;
			x42 = shr64(x41, 6u64 as u32);
			let t27 = lo(x41) & t8;
			x43 = cat_w(lo(t27), Z8);
			x44 = shl64(x42, 3u64 as u32);
			x45 = x11 + x44;
			let t28 = x0 + x45;
			x46 = lda_u64(t28, live);
			let t29 = x45 + splat64(8u64);
			let t30 = x0 + t29;
			x47 = lda_u64(t30, live);
			let t31: R<8> = lo(x43);
			let t32 = t31 & t8;
			let t33: R<8> = lo(t32);
			x48 = shrv64(x46, t33);
			x49 = shl64(x47, 1u64 as u32);
			x50 = splat64(63u64) - x43;
			let t34: R<8> = lo(x50);
			let t35 = t34 & t8;
			let t36: R<8> = lo(t35);
			x51 = shlv64(x49, t36);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8 + x53;
			x55 = x54;
			x12 = x55;
		} else {
			let t37 = splat(3u32);
			let t38 = ceq_r(x6, t37);
			x56 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
			let t39 = cne_r(x56, t12);
			let t40 = t39 & live;
			if any(&t40) {
				let t41 = x3 + splat64(32u64);
				let t42 = x0 + t41;
				x57 = lda_u64(t42, live);
				let t43 = x3 + splat64(40u64);
				let t44 = x0 + t43;
				x14 = lda_u64(t44, live);
				x58 = sar64(x57, 16i64 as u32);
				let t45 = splat(65535u32);
				let t46 = lo(x57) & t45;
				x59 = cat_w(lo(t46), Z8);
				x60 = x5 * x58;
				x61 = x5 * x59;
				x62 = shr64(x61, 16u64 as u32);
				x15 = x60 + x62;
				let t47 = eq64(x7, splat64(0u64));
				x63 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r])));
				x16 = x5 * x7;
				let t48 = cne_r(x63, t12);
				let t49 = t48 & live;
				if any(&t49) {
					x64 = 0u64;
					x65 = x64;
					x17 = splat64(x65);
				} else {
					x66 = shr64(x16, 6u64 as u32);
					let t50 = lo(x16) & t8;
					x67 = cat_w(lo(t50), Z8);
					x68 = shl64(x66, 3u64 as u32);
					x69 = x11 + x68;
					let t51 = x0 + x69;
					x70 = lda_u64(t51, live);
					let t52 = x69 + splat64(8u64);
					let t53 = x0 + t52;
					x71 = lda_u64(t53, live);
					let t54: R<8> = lo(x67);
					let t55 = t54 & t8;
					let t56: R<8> = lo(t55);
					x72 = shrv64(x70, t56);
					x73 = shl64(x71, 1u64 as u32);
					x74 = splat64(63u64) - x67;
					let t57: R<8> = lo(x74);
					let t58 = t57 & t8;
					let t59: R<8> = lo(t58);
					x75 = shlv64(x73, t59);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = x78;
				}
				x79 = x8 + x15;
				x80 = x79 + x14;
				x81 = x80 + x17;
				x82 = x81;
				x13 = x82;
			} else {
				let t60 = splat(2u32);
				let t61 = ceq_r(x6, t60);
				x83 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
				let t62 = cne_r(x83, t12);
				let t63 = t62 & live;
				if any(&t63) {
					let t64 = x3 + splat64(12u64);
					let t65 = x0 + t64;
					x84 = lda_u32(t65, live);
					x19 = cat_w(lo(x84), Z8);
					x85 = 1u64;
					let t66: R<8> = lo(x19);
					let t67 = t66 & t8;
					let t68: R<8> = lo(t67);
					x86 = shlv64(splat64(x85), t68);
					x87 = x86 + splat64(18446744073709551615u64);
					let t69 = ge64(x19, splat64(64u64));
					x88 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r])));
					x89 = 18446744073709551615u64;
					let t70 = cne_r(x88, t12);
					let mut t71 = Z16;
					let t72 = live & t70;
					let t73 = live & !t70;
					{
						let t74 = splat64(x89);
						t71 = bsl_w(t72, t74, t71);
					}
					{
						t71 = bsl_w(t73, x87, t71);
					}
					x20 = t71;
					let t75 = x3 + splat64(16u64);
					let t76 = x0 + t75;
					x90 = lda_u32(t76, live);
					x91 = cat_w(lo(x90), Z8);
					let t77 = x3 + splat64(56u64);
					let t78 = x0 + t77;
					x92 = lda_u32(t78, live);
					x93 = sx64(x92);
					x94 = x3 + splat64(56u64);
					x95 = x94 & splat64(18446744073709551608u64);
					x96 = x93 * splat64(8u64);
					x21 = x95 + x96;
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					't79: loop {
						if !(1i32 != 0) { break; }
						't80: {
							x25 = x23 - x22;
							let t81 = lt64(splat64(1u64), x25);
							x100 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t81[r])));
							let t82 = cne_r(x100, t12);
							let t83 = t82 & live;
							if any(&t83) {
								x101 = shr64(x25, 1u64 as u32);
								x102 = x22 + x101;
								x103 = x102 * x19;
								x104 = shr64(x103, 6u64 as u32);
								let t84 = lo(x103) & t8;
								x105 = cat_w(lo(t84), Z8);
								x106 = shl64(x104, 3u64 as u32);
								x107 = x21 + x106;
								let t85 = x0 + x107;
								x108 = lda_u64(t85, live);
								let t86 = x107 + splat64(8u64);
								let t87 = x0 + t86;
								x109 = lda_u64(t87, live);
								let t88: R<8> = lo(x105);
								let t89 = t88 & t8;
								let t90: R<8> = lo(t89);
								x110 = shrv64(x108, t90);
								x111 = shl64(x109, 1u64 as u32);
								x112 = splat64(63u64) - x105;
								let t91: R<8> = lo(x112);
								let t92 = t91 & t8;
								let t93: R<8> = lo(t92);
								x113 = shlv64(x111, t93);
								x114 = x110 | x113;
								x115 = x114 & x20;
								let t94 = ge64(x5, x115);
								x116 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t94[r])));
								let t95 = cne_r(x116, t12);
								let mut t96 = Z16;
								let t97 = live & t95;
								let t98 = live & !t95;
								{
									t96 = bsl_w(t97, x102, t96);
								}
								{
									t96 = bsl_w(t98, x22, t96);
								}
								x117 = t96;
								let t99 = cne_r(x116, t12);
								let mut t100 = Z16;
								let t101 = live & t99;
								let t102 = live & !t99;
								{
									t100 = bsl_w(t101, x23, t100);
								}
								{
									t100 = bsl_w(t102, x102, t100);
								}
								x118 = t100;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't80;
							} else {
								x121 = x22;
								x24 = x121;
								break 't79;
							}
						}
					}
					x122 = x24 * x7;
					x123 = shr64(x122, 6u64 as u32);
					let t103 = lo(x122) & t8;
					x124 = cat_w(lo(t103), Z8);
					x125 = shl64(x123, 3u64 as u32);
					x126 = x11 + x125;
					let t104 = x0 + x126;
					x127 = lda_u64(t104, live);
					let t105 = x126 + splat64(8u64);
					let t106 = x0 + t105;
					x128 = lda_u64(t106, live);
					let t107: R<8> = lo(x124);
					let t108 = t107 & t8;
					let t109: R<8> = lo(t108);
					x129 = shrv64(x127, t109);
					x130 = shl64(x128, 1u64 as u32);
					x131 = splat64(63u64) - x124;
					let t110: R<8> = lo(x131);
					let t111 = t110 & t8;
					let t112: R<8> = lo(t111);
					x132 = shlv64(x130, t112);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8 + x134;
					x136 = x135;
					x18 = x136;
				} else {
					let t113 = splat(5u32);
					let t114 = ceq_r(x6, t113);
					x137 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r])));
					let t115 = cne_r(x137, t12);
					let t116 = t115 & live;
					if any(&t116) {
						let t117 = x3 + splat64(12u64);
						let t118 = x0 + t117;
						x138 = lda_u32(t118, live);
						x139 = cat_w(lo(x138), Z8);
						x140 = 1u64;
						let t119: R<8> = lo(x139);
						let t120 = t119 & t8;
						let t121: R<8> = lo(t120);
						x141 = shlv64(splat64(x140), t121);
						x142 = x141 + splat64(18446744073709551615u64);
						let t122 = ge64(x139, splat64(64u64));
						x143 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t122[r])));
						x144 = 18446744073709551615u64;
						let t123 = cne_r(x143, t12);
						let mut t124 = Z16;
						let t125 = live & t123;
						let t126 = live & !t123;
						{
							let t127 = splat64(x144);
							t124 = bsl_w(t125, t127, t124);
						}
						{
							t124 = bsl_w(t126, x142, t124);
						}
						x145 = t124;
						x146 = x5 * x139;
						x147 = shr64(x146, 6u64 as u32);
						let t128 = lo(x146) & t8;
						x148 = cat_w(lo(t128), Z8);
						x149 = shl64(x147, 3u64 as u32);
						x150 = x11 + x149;
						let t129 = x0 + x150;
						x151 = lda_u64(t129, live);
						let t130 = x150 + splat64(8u64);
						let t131 = x0 + t130;
						x152 = lda_u64(t131, live);
						let t132: R<8> = lo(x148);
						let t133 = t132 & t8;
						let t134: R<8> = lo(t133);
						x153 = shrv64(x151, t134);
						x154 = shl64(x152, 1u64 as u32);
						x155 = splat64(63u64) - x148;
						let t135: R<8> = lo(x155);
						let t136 = t135 & t8;
						let t137: R<8> = lo(t136);
						x156 = shlv64(x154, t137);
						x157 = x153 | x156;
						x158 = x157 & x145;
						let t138 = x3 + splat64(56u64);
						let t139 = x0 + t138;
						x159 = lda_u32(t139, live);
						x160 = sx64(x159);
						x161 = x3 + splat64(56u64);
						x162 = x161 & splat64(18446744073709551608u64);
						x163 = x160 * splat64(8u64);
						x164 = x162 + x163;
						x165 = x158 * x7;
						x166 = shr64(x165, 6u64 as u32);
						let t140 = lo(x165) & t8;
						x167 = cat_w(lo(t140), Z8);
						x168 = shl64(x166, 3u64 as u32);
						x169 = x164 + x168;
						let t141 = x0 + x169;
						x170 = lda_u64(t141, live);
						let t142 = x169 + splat64(8u64);
						let t143 = x0 + t142;
						x171 = lda_u64(t143, live);
						let t144: R<8> = lo(x167);
						let t145 = t144 & t8;
						let t146: R<8> = lo(t145);
						x172 = shrv64(x170, t146);
						x173 = shl64(x171, 1u64 as u32);
						x174 = splat64(63u64) - x167;
						let t147: R<8> = lo(x174);
						let t148 = t147 & t8;
						let t149: R<8> = lo(t148);
						x175 = shlv64(x173, t149);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8 + x177;
						x179 = x178;
						x26 = x179;
					} else {
						let t150 = x3 + splat64(12u64);
						let t151 = x0 + t150;
						x180 = lda_u32(t151, live);
						x181 = cat_w(lo(x180), Z8);
						x182 = 1u64;
						let t152: R<8> = lo(x181);
						let t153 = t152 & t8;
						let t154: R<8> = lo(t153);
						x183 = shlv64(splat64(x182), t154);
						x184 = x183 + splat64(18446744073709551615u64);
						let t155 = ge64(x181, splat64(64u64));
						x185 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t155[r])));
						x186 = 18446744073709551615u64;
						let t156 = cne_r(x185, t12);
						let mut t157 = Z16;
						let t158 = live & t156;
						let t159 = live & !t156;
						{
							let t160 = splat64(x186);
							t157 = bsl_w(t158, t160, t157);
						}
						{
							t157 = bsl_w(t159, x184, t157);
						}
						x187 = t157;
						let t161 = x3 + splat64(16u64);
						let t162 = x0 + t161;
						x188 = lda_u32(t162, live);
						x189 = cat_w(lo(x188), Z8);
						let t163 = x3 + splat64(56u64);
						let t164 = x0 + t163;
						x190 = lda_u32(t164, live);
						x191 = sx64(x190);
						x192 = x3 + splat64(56u64);
						x193 = x192 & splat64(18446744073709551608u64);
						x194 = x191 * splat64(8u64);
						x195 = x193 + x194;
						x196 = x189 * x7;
						x197 = x196 + splat64(63u64);
						x198 = shr64(x197, 6u64 as u32);
						x199 = x198 + splat64(1u64);
						x200 = shl64(x199, 6u64 as u32);
						x201 = shr64(x5, 7u64 as u32);
						x202 = x201 * x7;
						x203 = shr64(x202, 6u64 as u32);
						let t165 = lo(x202) & t8;
						x204 = cat_w(lo(t165), Z8);
						x205 = shl64(x203, 3u64 as u32);
						x206 = x195 + x205;
						let t166 = x0 + x206;
						x207 = lda_u64(t166, live);
						let t167 = x206 + splat64(8u64);
						let t168 = x0 + t167;
						x208 = lda_u64(t168, live);
						let t169: R<8> = lo(x204);
						let t170 = t169 & t8;
						let t171: R<8> = lo(t170);
						x209 = shrv64(x207, t171);
						x210 = shl64(x208, 1u64 as u32);
						x211 = splat64(63u64) - x204;
						let t172: R<8> = lo(x211);
						let t173 = t172 & t8;
						let t174: R<8> = lo(t173);
						x212 = shlv64(x210, t174);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201 * x181;
						x216 = x200 + x215;
						x217 = shr64(x216, 6u64 as u32);
						let t175 = lo(x216) & t8;
						x218 = cat_w(lo(t175), Z8);
						x219 = shl64(x217, 3u64 as u32);
						x220 = x195 + x219;
						let t176 = x0 + x220;
						x221 = lda_u64(t176, live);
						let t177 = x220 + splat64(8u64);
						let t178 = x0 + t177;
						x222 = lda_u64(t178, live);
						let t179: R<8> = lo(x218);
						let t180 = t179 & t8;
						let t181: R<8> = lo(t180);
						x223 = shrv64(x221, t181);
						x224 = shl64(x222, 1u64 as u32);
						x225 = splat64(63u64) - x218;
						let t182: R<8> = lo(x225);
						let t183 = t182 & t8;
						let t184: R<8> = lo(t183);
						x226 = shlv64(x224, t184);
						x227 = x223 | x226;
						x228 = x227 & x187;
						let t185 = splat(127u32);
						let t186 = lo(x228) & t185;
						x229 = cat_w(lo(t186), Z8);
						x230 = shr64(x228, 7u64 as u32);
						let t187 = lo(x5) & t185;
						x231 = cat_w(lo(t187), Z8);
						x232 = x231 * x229;
						x233 = x230 + x232;
						x234 = 1u64;
						let t188: R<8> = lo(x229);
						let t189 = t188 & t8;
						let t190: R<8> = lo(t189);
						x235 = shlv64(splat64(x234), t190);
						x236 = x235 + splat64(18446744073709551615u64);
						let t191 = ge64(x229, splat64(64u64));
						x237 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t191[r])));
						x238 = 18446744073709551615u64;
						let t192 = cne_r(x237, t12);
						let mut t193 = Z16;
						let t194 = live & t192;
						let t195 = live & !t192;
						{
							let t196 = splat64(x238);
							t193 = bsl_w(t194, t196, t193);
						}
						{
							t193 = bsl_w(t195, x236, t193);
						}
						x239 = t193;
						x240 = shr64(x233, 6u64 as u32);
						let t197 = lo(x233) & t8;
						x241 = cat_w(lo(t197), Z8);
						x242 = shl64(x240, 3u64 as u32);
						x243 = x11 + x242;
						let t198 = x0 + x243;
						x244 = lda_u64(t198, live);
						let t199 = x243 + splat64(8u64);
						let t200 = x0 + t199;
						x245 = lda_u64(t200, live);
						let t201: R<8> = lo(x241);
						let t202 = t201 & t8;
						let t203: R<8> = lo(t202);
						x246 = shrv64(x244, t203);
						x247 = shl64(x245, 1u64 as u32);
						x248 = splat64(63u64) - x241;
						let t204: R<8> = lo(x248);
						let t205 = t204 & t8;
						let t206: R<8> = lo(t205);
						x249 = shlv64(x247, t206);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8 + x214;
						x253 = x252 + x251;
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn ie6f0417c0a715430(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: &mut [R<8>; 16], x4: R<8>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = (*x3)[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z8;
		let t9 = t7 + t8;
		let t10: R<8> = lo(t9);
		let t11 = x0 + cat_w(t10, Z8);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*x3)[t12], t13);
		let mut t15 = Z8;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat(4u32);
		let t23 = t21 + t22;
		let t24: R<8> = lo(t23);
		let t25 = x0 + cat_w(t24, Z8);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<8> = lo(t28);
	let t30 = x0 + cat_w(t29, Z8);
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = x1 + t32;
	let t34: R<8> = lo(t33);
	let t35 = x0 + cat_w(t34, Z8);
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = x1 + t36;
	i0bd272bbcaad3414(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `layer_part_of`.
pub(super) unsafe fn ie77ecfcd3221b227(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z16;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = icfcc48fd3f9f5ed6(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `sk_vlen`.
pub(super) unsafe fn ie7c9ed67ddbd27fe(l: &Launch, lid0: u32, k: R<8>, mut x0: R<16>) -> R<8> {
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words16(x0);
				let mut x0_j: u64 = (t3[32 + j] as u64) << 32 | t3[j] as u64;
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words16(x0);
				t6[j] = x0_j as u32;
				t6[32 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs16(t6);
				let mut t7 = words8(x1);
				t7[j] = x1_j as u32;
				x1 = regs8(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `sk_group_emit`.
pub(super) unsafe fn ie91c38764679f091(l: &Launch, lid0: u32, x0: R<16>, x1: R<16>, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<8> {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z8; 15];
	let [mut x11, mut x26] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t3);
	x7 = splat(2u32.wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = Z8;
	let t8 = ceq_r(t6, t7);
	let t9 = t5 & t8;
	{
		let t10 = x1 + splat64(x2 as u64);
		let t11 = splat(1u8 as u32);
		sta_u8(t10, t9, t11);
		let t12: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255))));
		let t13 = x1 + splat64(x2.wrapping_add(1u32) as u64);
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat(x2.wrapping_add(2u32));
		let t16 = i3d04a19cad9993a6(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = x0 + splat64(80u64);
			let t22: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t23: R<8> = lo(t18);
			let t24 = t21 + cat_w(t23, Z8);
			let t25 = lda_u8(t24, splat(u32::MAX));
			let t26 = splat(x2);
			let t27 = t26 + x7;
			let t28 = t27 + t18;
			let t29: R<8> = lo(t28);
			let t30 = x1 + cat_w(t29, Z8);
			staf_u8(t30, t25);
			x8 = x8.wrapping_add(x4);
		}
		let mut t31 = live;
		loop {
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = t31 & t34;
			if !any(&t31) { break; }
			let t35 = x0 + splat64(80u64);
			let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t37: R<8> = lo(t32);
			let t38 = t35 + cat_w(t37, Z8);
			let t39 = lda_u8(t38, t31);
			let t40 = splat(x2);
			let t41 = t40 + x7;
			let t42 = t41 + t32;
			let t43: R<8> = lo(t42);
			let t44 = x1 + cat_w(t43, Z8);
			sta_u8(t44, t31, t39);
			let t45 = t31 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t46 = splat(256u32);
	x7 = x7 + t46;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = Z16;
		let t50 = !t48;
		if any(&t48) {
			let t51 = x0 + splat64(336u64);
			let t52: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(336u64 as u64 as usize));
			let t53: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t47[r])));
			let t54: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t47[r])));
			let t55 = cat_w(t53, t54);
			let t56 = t51 + t55;
			let t57 = lda_u32(t56, t48);
			let t58 = sx64(t57);
			let t59: R<16>;
			let t60 = bits(&t48);
			if t60.count_ones() <= 2 {
				let t61 = words16(t58);
				let mut t62 = [0u32; 64];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = splat64((((t61[32 + j] as u64) << 32 | t61[j] as u64) as i64) as u64);
					let t65 = i1cee105e20ee723a(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[32 + j] = vgetq_lane_u32::<0>(t65[8]);
				}
				t59 = regs16(t62);
			} else {
				t59 = i1cee105e20ee723a(l, lid0, t48, t58);
			}
			t49 = bsl_w(t48, t59, t49);
		}
		{
			let t66 = splat64(0u64);
			t49 = bsl_w(t50, t66, t49);
		}
		x11 = t49;
		let t67 = clt_r(t47, t46);
		let mut t68 = Z8;
		let t69 = !t67;
		if any(&t67) {
			let t70: R<8>;
			let t71 = bits(&t67);
			if t71.count_ones() <= 2 {
				let t72 = words16(x11);
				let mut t73 = [0u32; 32];
				let mut t74 = t71;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = splat64((t72[32 + j] as u64) << 32 | t72[j] as u64);
					let t76 = ie7c9ed67ddbd27fe(l, lid0, splat(u32::MAX), t75);
					t73[j] = vgetq_lane_u32::<0>(t76[0]);
				}
				t70 = regs8(t73);
			} else {
				t70 = ie7c9ed67ddbd27fe(l, lid0, t67, x11);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t77 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
		let t78 = iota(0u32);
		x12_0 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t78, 8);
		x12_4 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(4) as *const u8, t78, 8);
		let t79 = ne64(x1, splat64(0u64));
		let t80 = clt_r(t47, t46);
		let t81 = t79 & t80;
		{
			let t82 = splat(x2);
			let t83 = t82 + x7;
			let t84 = t83 + x12_0;
			let t85 = i78af36a2b5e79b49(l, lid0, t81, x1, t84, x11);
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	let t86 = ceq_r(x6, t7);
	if any(&t86) {
		let t87 = x0 + splat64(16u64);
		let t88: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(16u64 as u64 as usize));
		let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
		x13 = lo(t89);
		let t90 = cat_w(lo(x13), Z8);
		x14 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t90);
		x15 = 0u32;
		loop {
			let t91 = splat(x15);
			let t92 = clt_r(t91, x13);
			if !any(&t92) { break; }
			let t93 = x0 + splat64(1360u64);
			let t94: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t95 = t93 + splat64((x15 as u64).wrapping_mul(16u64));
			let t96: [usize; 32] = core::array::from_fn(|j| t94[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t97 = t95 + splat64(0u64.wrapping_mul(8u64));
			let t98: [usize; 32] = core::array::from_fn(|j| t96[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = i1cee105e20ee723a(l, lid0, splat(u32::MAX), t99);
			let t101 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t100);
			let t102 = x0 + splat64(1360u64);
			let t103: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t104 = t102 + splat64((x15 as u64).wrapping_mul(16u64));
			let t105: [usize; 32] = core::array::from_fn(|j| t103[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t106 = t104 + splat64(1u64.wrapping_mul(8u64));
			let t107: [usize; 32] = core::array::from_fn(|j| t105[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
			let t109 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t108);
			x14 = x14.wrapping_add(t101.wrapping_add(t109));
			let t110 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t111 = ne64(x1, splat64(0u64));
		let t112 = ceq_r(t6, t7);
		let t113 = t111 & t112;
		{
			let t114 = splat(x2);
			let t115 = t114 + x7;
			let t116 = cat_w(lo(x13), Z8);
			x16 = i3d04a19cad9993a6(l, lid0, t113, x1, t115, t116);
			x17 = 0u32;
			loop {
				let t117 = splat(x17);
				let t118 = clt_r(t117, x13);
				let t119 = t118 & t113;
				if !any(&t119) { break; }
				let t120 = x0 + splat64(1360u64);
				let t121: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t122 = t120 + splat64((x17 as u64).wrapping_mul(16u64));
				let t123: [usize; 32] = core::array::from_fn(|j| t121[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t124 = t122 + splat64(0u64.wrapping_mul(8u64));
				let t125: [usize; 32] = core::array::from_fn(|j| t123[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
				let t127 = i1cee105e20ee723a(l, lid0, t113, t126);
				let t128 = i3d04a19cad9993a6(l, lid0, t113, x1, x16, t127);
				let t129 = x0 + splat64(1360u64);
				let t130: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t131 = t129 + splat64((x17 as u64).wrapping_mul(16u64));
				let t132: [usize; 32] = core::array::from_fn(|j| t130[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t133 = t131 + splat64(1u64.wrapping_mul(8u64));
				let t134: [usize; 32] = core::array::from_fn(|j| t132[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t135 = ldj_u64(|j| (t134[j] as *const u8) as *const u8);
				x16 = i3d04a19cad9993a6(l, lid0, t113, x1, t128, t135);
				let t136 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t137 = splat(x14);
		res = x7 + t137;
		return res;
	}
	let t138 = splat(2u32);
	let t139 = ceq_r(x6, t138);
	if any(&t139) {
		let t140 = x0 + splat64(48u64);
		let t141: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(48u64 as u64 as usize));
		let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		x18 = lo(t142);
		x19 = t7;
		x20 = x3;
		let mut t143 = live;
		loop {
			let t144 = bits(&t143);
			if t144.count_ones() <= 2 {
				let mut t145 = t144;
				while t145 != 0 {
					let j = t145.trailing_zeros() as usize;
					t145 &= t145 - 1;
					let t146 = words16(x0);
					let mut x0_j: *const u8 = ((t146[32 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8;
					let t147 = words8(x18);
					let mut x18_j: u32 = t147[j];
					let t148 = words8(x19);
					let mut x19_j: u32 = t148[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18_j) { break; }
						let mut t149: bool = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t149 {
							t149 = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t150: u32;
						if t149 {
							t150 = 1u32;
						} else {
							t150 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t150);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t151 = words8(x19);
					t151[j] = x19_j as u32;
					x19 = regs8(t151);
				}
				break;
			}
			let t152 = iota(x20);
			let t153 = clt_r(t152, x18);
			t143 = t143 & t153;
			if !any(&t143) { break; }
			let t154 = x0 + splat64(18768u64);
			let t155: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t156: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r])));
			let t157: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r])));
			let t158 = cat_w(t156, t157);
			let t159 = t154 + t158;
			let t160 = t159 + splat64(0u64.wrapping_mul(8u64));
			let t161 = lda_u64(t160, t143);
			let t162 = ne64(t161, splat64((-1i64) as u64));
			let t163 = x0 + splat64(18768u64);
			let t164: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t165: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r])));
			let t166: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r])));
			let t167 = cat_w(t165, t166);
			let t168 = t163 + t167;
			let t169 = t168 + splat64(1u64.wrapping_mul(8u64));
			let t170 = lda_u64(t169, t143);
			let t171 = lt64s(splat64(0i64 as u64), t170);
			let t172 = t162 & t171;
			let mut t173 = Z8;
			let t174 = t143 & t172;
			let t175 = t143 & !t172;
			{
				let t176 = splat(1u32);
				t173 = bsl_r(t174, t176, t173);
			}
			{
				t173 = bsl_r(t175, t7, t173);
			}
			let t177 = x19 + t173;
			x19 = bsl_r(t143, t177, x19);
			let t178 = t143 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t179 = i72356638ef934b81(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t179);
		let t180 = ne64(x1, splat64(0u64));
		let t181 = ceq_r(t6, t7);
		let t182 = t180 & t181;
		{
			let t183 = splat(x2);
			let t184 = t183 + x7;
			let t185 = cat_w(lo(x19), Z8);
			let t186 = i78af36a2b5e79b49(l, lid0, t182, x1, t184, t185);
		}
		let t187 = cat_w(lo(x19), Z8);
		let t188 = ie7c9ed67ddbd27fe(l, lid0, splat(u32::MAX), t187);
		x7 = x7 + t188;
		x21 = 0u32;
		loop {
			let t189 = splat(x21);
			let t190 = clt_r(t189, x18);
			if !any(&t190) { break; }
			x22 = x3.wrapping_add(x21);
			let t191 = iota(x22);
			let t192 = clt_r(t191, x18);
			let t193 = x0 + splat64(18768u64);
			let t194: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t195: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
			let t196: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
			let t197 = cat_w(t195, t196);
			let t198 = t193 + t197;
			let t199 = t198 + splat64(0u64.wrapping_mul(8u64));
			let t200 = lda_u64(t199, splat(u32::MAX));
			let t201 = ne64(t200, splat64((-1i64) as u64));
			let t202 = t192 & t201;
			let t203 = x0 + splat64(18768u64);
			let t204: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t205: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
			let t206: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
			let t207 = cat_w(t205, t206);
			let t208 = t203 + t207;
			let t209 = t208 + splat64(1u64.wrapping_mul(8u64));
			let t210 = lda_u64(t209, splat(u32::MAX));
			let t211 = lt64s(splat64(0i64 as u64), t210);
			x23 = t202 & t211;
			let mut t212 = Z8;
			let t213 = !x23;
			if any(&x23) {
				let t214 = x0 + splat64(18768u64);
				let t215: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t216: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t217: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t218 = cat_w(t216, t217);
				let t219 = t214 + t218;
				let t220 = t219 + splat64(0u64.wrapping_mul(8u64));
				let t221 = lda_u64(t220, x23);
				let t222 = ie7c9ed67ddbd27fe(l, lid0, x23, t221);
				let t223 = x0 + splat64(18768u64);
				let t224: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t225: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t226: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t227 = cat_w(t225, t226);
				let t228 = t223 + t227;
				let t229 = t228 + splat64(1u64.wrapping_mul(8u64));
				let t230 = lda_u64(t229, x23);
				let t231 = ie7c9ed67ddbd27fe(l, lid0, x23, t230);
				let t232 = t222 + t231;
				t212 = bsl_r(x23, t232, t212);
			}
			{
				t212 = bsl_r(t213, t7, t212);
			}
			let t233 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t212, x3, x4, arg8);
			let t234 = iota(0u32);
			x24_0 = ld_u32((t233.as_ptr() as *const u8) as *const u8, t234, 8);
			x24_4 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(4) as *const u8, t234, 8);
			let t235 = ne64(x1, splat64(0u64));
			let t236 = t235 & x23;
			{
				let t237 = splat(x2);
				let t238 = t237 + x7;
				let t239 = t238 + x24_0;
				let t240 = x0 + splat64(18768u64);
				let t241: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t242: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t243: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t244 = cat_w(t242, t243);
				let t245 = t240 + t244;
				let t246 = t245 + splat64(0u64.wrapping_mul(8u64));
				let t247 = lda_u64(t246, t236);
				let t248 = i78af36a2b5e79b49(l, lid0, t236, x1, t239, t247);
				let t249 = x0 + splat64(18768u64);
				let t250: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t251: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t252: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t253 = cat_w(t251, t252);
				let t254 = t249 + t253;
				let t255 = t254 + splat64(1u64.wrapping_mul(8u64));
				let t256 = lda_u64(t255, t236);
				let t257 = i78af36a2b5e79b49(l, lid0, t236, x1, t248, t256);
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t258 = splat(1u32);
	x25 = ceq_r(x6, t258);
	let mut t259 = Z16;
	let t260 = !x25;
	{
		let t261 = x0 + splat64(2384u64);
		let t262: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(2384u64 as u64 as usize));
		t259 = bsl_w(x25, t261, t259);
	}
	{
		let t263 = x0 + splat64(51536u64);
		let t264: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(51536u64 as u64 as usize));
		t259 = bsl_w(t260, t263, t259);
	}
	x26 = t259;
	let t265 = addrs_w(x26, splat(u32::MAX));
	let mut t266 = Z8;
	let t267 = !x25;
	{
		let t268 = splat(4096u32);
		t266 = bsl_r(x25, t268, t266);
	}
	{
		let t269 = splat(8192u32);
		t266 = bsl_r(t267, t269, t266);
	}
	x27 = t266;
	x28 = t7;
	x29 = x3;
	let mut t270 = live;
	loop {
		let t271 = bits(&t270);
		if t271.count_ones() <= 2 {
			let mut t272 = t271;
			while t272 != 0 {
				let j = t272.trailing_zeros() as usize;
				t272 &= t272 - 1;
				let t273 = words16(x26);
				let mut x26_j: *const u8 = ((t273[32 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8;
				let t274 = words8(x27);
				let mut x27_j: u32 = t274[j];
				let t275 = words8(x28);
				let mut x28_j: u32 = t275[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27_j) { break; }
					let t276: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t276 = 1u32;
					} else {
						t276 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t276);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t277 = words8(x28);
				t277[j] = x28_j as u32;
				x28 = regs8(t277);
			}
			break;
		}
		let t278 = iota(x29);
		let t279 = clt_r(t278, x27);
		t270 = t270 & t279;
		if !any(&t270) { break; }
		let t280: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t278[r])));
		let t281: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t278[r])));
		let t282 = cat_w(t280, t281);
		let t283 = x26 + t282;
		let t284 = lda_u32(t283, t270);
		let t285 = cne_r(t284, t7);
		let mut t286 = Z8;
		let t287 = t270 & t285;
		let t288 = t270 & !t285;
		{
			t286 = bsl_r(t287, t258, t286);
		}
		{
			t286 = bsl_r(t288, t7, t286);
		}
		let t289 = x28 + t286;
		x28 = bsl_r(t270, t289, x28);
		let t290 = t270 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t291 = i72356638ef934b81(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t291);
	let t292 = ne64(x1, splat64(0u64));
	let t293 = ceq_r(t6, t7);
	let t294 = t292 & t293;
	{
		let t295 = splat(x2);
		let t296 = t295 + x7;
		let t297 = cat_w(lo(x28), Z8);
		x30 = i78af36a2b5e79b49(l, lid0, t294, x1, t296, t297);
		let t298 = x25 & t294;
		if any(&t298) {
			let t299 = x0 + splat64(24u64);
			let t300: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
			let t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = i1cee105e20ee723a(l, lid0, t294, t301);
			let t303 = i3d04a19cad9993a6(l, lid0, t294, x1, x30, t302);
		}
	}
	let t304 = cat_w(lo(x28), Z8);
	let t305 = ie7c9ed67ddbd27fe(l, lid0, splat(u32::MAX), t304);
	let mut t306 = Z8;
	let t307 = !x25;
	if any(&x25) {
		let t308 = x0 + splat64(24u64);
		let t309: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
		let t310 = ldj_u64(|j| (t309[j] as *const u8) as *const u8);
		let t311 = i1cee105e20ee723a(l, lid0, x25, t310);
		let t312: R<8>;
		let t313 = bits(&x25);
		if t313.count_ones() <= 2 {
			let t314 = words16(t311);
			let mut t315 = [0u32; 32];
			let mut t316 = t313;
			while t316 != 0 {
				let j = t316.trailing_zeros() as usize;
				t316 &= t316 - 1;
				let t317 = splat64((t314[32 + j] as u64) << 32 | t314[j] as u64);
				let t318 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t317);
				t315[j] = t318;
			}
			t312 = regs8(t315);
		} else {
			let t319 = i57de9b3acce46712(l, lid0, x25, t311);
			t312 = splat(t319);
		}
		t306 = bsl_r(x25, t312, t306);
	}
	{
		t306 = bsl_r(t307, t7, t306);
	}
	let t320 = t305 + t306;
	x7 = x7 + t320;
	res = ia99ea16a09bc1683(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `ord_of`.
pub(super) unsafe fn ie9a57a23f1c271f6(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = Z16;
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = id82e3f7ba45cd0d0(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i3ab814a9fa019e6a(l, lid0, live, t3, t4);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u32(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words8(t8);
		stj_u32(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words8(t8);
	stj_u32(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = i647c4b3d5d5da9a2(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t20 = words8(t8);
	stj_u8(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = t22 - t24;
	let t26 = words8(t8);
	stj_u32(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = t28 + t29;
	let t31 = splat(1u32);
	let t32 = t30 - t31;
	let t33: R<8> = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6))));
	let t34 = words8(t8);
	stj_u32(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = x4 + splat64(352u64);
	let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: R<8> = lo(t37);
	let t39 = splat(384u32);
	let t40 = t39 + t38;
	let t41 = words8(t8);
	stj_u32(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = t43 + t44;
	let t46 = words8(t8);
	stj_u32(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = t51 * t50;
	let t53 = splat(7u32);
	let t54 = t52 + t53;
	let t55 = splat(!7u32);
	let t56 = t54 & t55;
	let t57 = t48 + t56;
	let t58 = words8(t8);
	stj_u32(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = t63 * t62;
	let t65 = t60 + t64;
	let t66 = words8(t8);
	stj_u32(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = t68 + t69;
	let t71 = words8(t8);
	stj_u32(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ie9d4ec2264fb253e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 4160);
	i933f3ac571183a37(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 4160);
	res = i9f4b759c72a7bdff(l, lid0, live, t4, x1, x2);
	return res;
}

/// `stat_items`.
pub(super) unsafe fn iea4e7107905ef956(l: &Launch, lid0: u32, k: R<8>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn iea51d019b17d9400(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
	let t10 = i3a9ca5f6474f16e3(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i52a33c8f4bf24118(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = t15 + t16;
		let t18 = splat(1u32);
		let t19 = t17 - t18;
		let t20: R<8> = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6))));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `sk_label_add`.
pub(super) unsafe fn iea88410a21df8653(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) -> bool {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = x0 + splat64(56u64);
	let t4 = lda_u64(t3, live);
	let t5 = ge64(t4, splat64(1024u64));
	let t6 = live & t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(18768u64);
		let t9 = i2949c9afe1bb9537(l, lid0, t6, x0, x1);
		let t10: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t9[r])));
		let t11: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t9[r])));
		let t12 = cat_w(t10, t11);
		let t13 = t8 + t12;
		let t14 = t13 + splat64(0u64.wrapping_mul(8u64));
		let t15 = lda_u64(t14, t6);
		let t16 = eq64(t15, splat64((-1i64) as u64));
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = t7 & live;
	if any(&t17) {
		res = 0i32 != 0;
		return res;
	}
	ie236cdb1b11211de(l, lid0, live, x0);
	x3 = i2949c9afe1bb9537(l, lid0, live, x0, x1);
	let t18 = x0 + splat64(18768u64);
	let t19: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t20: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t21 = cat_w(t19, t20);
	let t22 = t18 + t21;
	let t23 = t22 + splat64(0u64.wrapping_mul(8u64));
	let t24 = lda_u64(t23, live);
	let t25 = eq64(t24, splat64((-1i64) as u64));
	let t26 = t25 & live;
	if any(&t26) {
		let t27 = x0 + splat64(18768u64);
		let t28: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t29: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = t31 + splat64(0u64.wrapping_mul(8u64));
		sta_u64(t32, live, x1);
		let t33 = x0 + splat64(18768u64);
		let t34: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t35: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t36 = cat_w(t34, t35);
		let t37 = t33 + t36;
		let t38 = t37 + splat64(1u64.wrapping_mul(8u64));
		let t39 = splat64(0i64 as u64);
		sta_u64(t38, live, t39);
		let t40 = x0 + splat64(56u64);
		let t41 = lda_u64(t40, live);
		let t42 = t41;
		let t43 = t41 + splat64(1u64);
		sta_u64(t40, live, t43);
	} else {
		let t44 = x0 + splat64(18768u64);
		let t45: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t46: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t47 = cat_w(t45, t46);
		let t48 = t44 + t47;
		let t49 = t48 + splat64(1u64.wrapping_mul(8u64));
		let t50 = lda_u64(t49, live);
		let t51 = eq64(t50, splat64(0i64 as u64));
		let t52 = t51 & live;
		if any(&t52) {
			let t53 = x0 + splat64(72u64);
			let t54 = lda_u64(t53, live);
			let t55 = t54;
			let t56 = t54 - splat64(1u64);
			sta_u64(t53, live, t56);
		}
	}
	let t57 = x0 + splat64(18768u64);
	let t58: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t59: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t60 = cat_w(t58, t59);
	let t61 = t57 + t60;
	let t62 = t61 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t62, live);
	let t63 = x0 + splat64(64u64);
	let t64 = lda_u64(t63, live);
	let t65 = splat64(2u64) * x4;
	let t66 = t65 * splat64(x2);
	let t67 = t66 + splat64(x2.wrapping_mul(x2));
	let t68 = t64 + t67;
	sta_u64(t63, live, t68);
	let t69 = x0 + splat64(18768u64);
	let t70: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t71: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t72 = cat_w(t70, t71);
	let t73 = t69 + t72;
	let t74 = t73 + splat64(1u64.wrapping_mul(8u64));
	let t75 = lda_u64(t74, live);
	let t76 = t75 + splat64((x2 as i64) as u64);
	sta_u64(t74, live, t76);
	res = 1i32 != 0;
	return res;
}

/// `consolidate_sort_items_n`.
pub(super) unsafe fn ieb04ff5a3a63b354(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
	res = idafc51b2bb995be7(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `k0_term`.
pub(super) unsafe fn ieba878a06f28fe39(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>, x3: &mut R<8>) -> R<8> {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = Z8;
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = ia06d7e7037d79df0(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		loop {
			let t9 = words8(t8);
			for j in 0..32 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t10, 200);
			let t12 = iota(0u32);
			let t13 = words8(t12);
			stj_u64(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w(lo(x2), Z8);
			let t15 = words8(t12);
			stj_u64(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16 = ia2a85b24047262f8(l, lid0, t8, x0b, x0i, x2);
			let t17 = words8(t12);
			stj_u64(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 24));
			let t18: R<8> = R(core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24))));
			let t19: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24))));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = splat64((x6.as_mut_ptr() as *const u8) as usize as u64) + t20;
			let t22 = cat_w(lo(t21), hi(t21));
			i6ca2dbef85233c18(l, lid0, t8, x1b, x1i, 3u32, t22);
			if !(0i32 != 0) { break; }
		}
	}
	let t23 = live & !t7;
	if any(&t23) {
		let t24 = splat(46u32);
		let t25 = ceq_r(x4, t24);
		let t26 = t23 & t25;
		if any(&t26) {
			let t27 = ia0b493279a8dc917(l, lid0, t26, x0b, x0i, x2);
			let t28 = Z8;
			let t29 = ceq_r(t27, t28);
			let t30 = t26 & t29;
			if any(&t30) {
				let mut t31 = t30;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t31, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
					res = bsl_r(t31, t28, res);
					live = live & !t31;
					t31 = t31 & live;
					if any(&t31) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t31 = t31 & t32;
					}
					if !any(&t31) { break; }
				}
			}
			let t33 = t26 & live;
			if any(&t33) {
				loop {
					let t34 = words8(t33);
					for j in 0..32 { if t34[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t35 = ix_on(t33, t0);
					let t36 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t35, 200);
					let t37 = iota(0u32);
					let t38 = words8(t37);
					stj_u64(t33, t36, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 24));
					let t39 = cat_w(lo(x2), Z8);
					let t40 = words8(t37);
					stj_u64(t33, t39, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t40[j] as usize * 24));
					let t41 = ia0b493279a8dc917(l, lid0, t33, x0b, x0i, x2);
					let t42 = cat_w(lo(t41), Z8);
					let t43 = words8(t37);
					stj_u64(t33, t42, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t43[j] as usize * 24));
					let t44: R<8> = R(core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(24))));
					let t45: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(24))));
					let t46 = cat_w(lo(t44), lo(t45));
					let t47 = splat64((x7.as_mut_ptr() as *const u8) as usize as u64) + t46;
					let t48 = cat_w(lo(t47), hi(t47));
					i6ca2dbef85233c18(l, lid0, t33, x1b, x1i, 4u32, t48);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t49 = t23 & !t25;
		if any(&t49) {
			let t50 = splat(44u32);
			let t51 = ceq_r(x4, t50);
			let t52 = t49 & t51;
			if any(&t52) {
				let t53 = i82f629063dbab136(l, lid0, t52, x0b, x0i, x2, &mut x5);
				let t54 = !t53;
				let t55 = t52 & t54;
				if any(&t55) {
					let mut t56 = t55;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t56, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t57 = splat(1u32);
						res = bsl_r(t56, t57, res);
						live = live & !t56;
						t56 = t56 & live;
						if any(&t56) {
							let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t56 = t56 & t58;
						}
						if !any(&t56) { break; }
					}
				}
				let t59 = t52 & live;
				if any(&t59) {
					loop {
						let t60 = words8(t59);
						for j in 0..32 { if t60[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t61 = ix_on(t59, t0);
						let t62 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t61, 200);
						let t63 = iota(0u32);
						let t64 = words8(t63);
						stj_u64(t59, t62, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t64[j] as usize * 24));
						let t65 = cat_w(lo(x2), Z8);
						let t66 = words8(t63);
						stj_u64(t59, t65, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t66[j] as usize * 24));
						let t67 = words8(t63);
						stj_u64(t59, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t67[j] as usize * 24));
						let t68: R<8> = R(core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(24))));
						let t69: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(24))));
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t70;
						let t72 = cat_w(lo(t71), hi(t71));
						i6ca2dbef85233c18(l, lid0, t59, x1b, x1i, 5u32, t72);
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t73 = t49 & !t51;
			if any(&t73) {
				let t74 = splat(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = t73 & t75;
				if any(&t76) {
					loop {
						let t77 = words8(t76);
						for j in 0..32 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = ix_on(t76, t0);
						let t79 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t78, 200);
						let t80 = iota(0u32);
						let t81 = words8(t80);
						stj_u64(t76, t79, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 16));
						let t82 = cat_w(lo(x2), Z8);
						let t83 = words8(t80);
						stj_u64(t76, t82, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t83[j] as usize * 16));
						let t84: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t80[r])));
						let t85: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t80[r])));
						let t86 = cat_w(t84, t85);
						let t87 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t86;
						let t88 = cat_w(lo(t87), hi(t87));
						i6ca2dbef85233c18(l, lid0, t76, x1b, x1i, 6u32, t88);
						if !(0i32 != 0) { break; }
					}
				}
				let t89 = t73 & !t75;
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t91 = splat(2u32);
						res = bsl_r(t90, t91, res);
						live = live & !t90;
						t90 = t90 & live;
						if any(&t90) {
							let t92 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t90 = t90 & t92;
						}
						if !any(&t90) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = bsl_r(live, t93, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_size`.
pub(super) unsafe fn iec0b331edfd3cca9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = i6ae3be6a423bb829(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<8> = lo(t6);
		let t8: R<8>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words8(t7);
			let mut t11 = [0u32; 32];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat(t10[j]);
				let t14 = i520caa401f923901(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs8(t11);
		} else {
			t8 = i520caa401f923901(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `umax`.
pub(super) unsafe fn iec923a33b47f9a1a(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = cgt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn iec9625c22b56c515(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = lo(t0) & t1;
	return res;
}

/// `ord_rank`.
pub(super) unsafe fn ied2292aa60f6324f(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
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
			let t13 = i13bd833139b837c7(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `parts_len`.
#[inline]
pub(super) unsafe fn ied47ec8e8577e8b9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn ied54200dad0485e4(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = icc9fc987fb923bdd(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `phase_stats`.
pub(super) unsafe fn ied938155b21a2aec(l: &Launch, lid0: u32, x0: R<16>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z8; 6];
	let [mut x13, mut x14, mut x16] = [Z16; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		let t0 = iota(x2i);
		let t1 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t3 = t1 * t2;
		let t4 = cge_r(x8, t3);
		if !any(&t4) { break; }
		let t5 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t7 = t5 * t6;
		x8 = x8 - t7;
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t9 = iota(x2i);
	let t10 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t11x = [0u32; 32];
	let mut t11y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..32 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4)), vld1q_u32(t11x.as_ptr().add(8)), vld1q_u32(t11x.as_ptr().add(12)), vld1q_u32(t11x.as_ptr().add(16)), vld1q_u32(t11x.as_ptr().add(20)), vld1q_u32(t11x.as_ptr().add(24)), vld1q_u32(t11x.as_ptr().add(28))]);
	let t12 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t13x = [0u32; 32];
	let mut t13y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))]);
	let t14 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	x11 = i9dc62015e99a40eb(l, lid0, splat(u32::MAX), x0, t14);
	let t15 = splat(1u32);
	let t16 = x10 + t15;
	let t17 = splat(1024u32);
	let t18 = t16 * t17;
	let t19 = clt_r(t18, x11);
	let mut t20 = Z8;
	let t21 = !t19;
	{
		let t22 = x10 + t15;
		let t23 = t22 * t17;
		t20 = bsl_r(t19, t23, t20);
	}
	{
		t20 = bsl_r(t21, x11, t20);
	}
	x12 = t20;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t24 = x10 * t17;
	let t25 = iota(x4);
	x15 = t24 + t25;
	let mut t26 = live;
	loop {
		let t27 = clt_r(x15, x12);
		t26 = t26 & t27;
		if !any(&t26) { break; }
		let t28 = ix_on(t26, t9);
		let t29 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 36);
		x16 = iafd807fc8ad06a93(l, lid0, t26, x0, t29, x15, x9);
		let t30 = lt64s(x16, x13);
		let mut t31 = Z16;
		let t32 = t26 & t30;
		let t33 = t26 & !t30;
		{
			t31 = bsl_w(t32, x16, t31);
		}
		{
			t31 = bsl_w(t33, x13, t31);
		}
		x13 = bsl_w(t26, t31, x13);
		let t34 = lt64s(x14, x16);
		let mut t35 = Z16;
		let t36 = t26 & t34;
		let t37 = t26 & !t34;
		{
			t35 = bsl_w(t36, x16, t35);
		}
		{
			t35 = bsl_w(t37, x14, t35);
		}
		x14 = bsl_w(t26, t35, x14);
		let t38 = t26 & live;
		let t39 = splat(x5);
		x15 = x15 + t39;
	}
	x13 = i0b1dd3814c300830(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i0b1dd3814c300830(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		let t40 = Z8;
		let t41 = cne_r(t25, t40);
		let t42 = live & t41;
		{
			live = live & !t42;
		}
		if any(&live) {
			let t43 = iota(x1i);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x1b as *const u8, t44, 40);
			let t46 = ix_on(live, t43);
			let t47 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t46, 40);
			let t48 = splat(16u32);
			let t49 = t48 * x3;
			let t50 = t47 + t49;
			let t51: R<8> = lo(t50);
			let t52 = t45 + cat_w(t51, Z8);
			sta_u64(t52, live, x13);
			let t53 = ix_on(live, t43);
			let t54 = ld_u64(x1b as *const u8, t53, 40);
			let t55 = ix_on(live, t43);
			let t56 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t55, 40);
			let t57 = t48 * x3;
			let t58 = t56 + t57;
			let t59 = splat(8u32);
			let t60 = t58 + t59;
			let t61: R<8> = lo(t60);
			let t62 = t54 + cat_w(t61, Z8);
			sta_u64(t62, live, x14);
		}
	}
}

/// `clif_f16_end`.
pub(super) unsafe fn iee35bd8658f1e728(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i06c3bb2863700b31(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = i3f5bbda40cfbf465(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i520caa401f923901(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = i564707fa4b421b4f(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 8) as *mut R<8>));
	return res;
}

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn ieeca98f2b961e5ec(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i9b066c806f799f32(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `own_hash`.
pub(super) unsafe fn ieed2c3e8c4aa7c87(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<16>, x4: R<8>) -> R<16> {
	let mut x6: u32 = 0;
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i9bc1a1cde8e49dc5(l, lid0, t0, x0, x1, x2, t4);
		let t6 = i693936ebc1b6e442(l, lid0, t0, x0, 0u64, x5, t5);
		x5 = bsl_w(t0, t6, x5);
		let t7 = t0 & live;
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn ief7fe23a36253239(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>) -> R<8> {
	let mut x10 = Z8;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z16; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 48u32);
	x6 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = splat64(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any(&t12) {
			let t13: R<8> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<8> = lo(x10);
			let t18 = ge64(cat_w(t17, Z8), x3);
			let t19 = t16 & t18;
			let t20: R<8> = lo(x10);
			let t21 = lt64(cat_w(t20, Z8), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<8> = t22;
			if any(&t23) {
				let t25: R<8> = lo(x10);
				let t26 = cat_w(t25, Z8) - x3;
				let t27 = id1ba0de4a2ec162a(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = t12 & t24;
			{
				res = bsl_r(t28, x10, res);
				live = live & !t28;
			}
		}
		let t29 = t1 & live;
		let t30 = x8 + splat64(1u64);
		x8 = t30 & x5;
		t1 = t1 & live;
	}
	res
}

/// `k0_is_statement`.
pub(super) unsafe fn iefbbdf0acd43a834(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = Z8;
	let t1 = cne_r(x1, t0);
	let t2 = live & t1;
	let mut t3: R<8> = t1;
	if any(&t2) {
		let t4 = x0 + splat64(8u64);
		let t5 = lda_u64(t4, t2);
		let t6 = x0 + splat64(32u64);
		let t7 = i86303e5913bfc979(l, lid0, t2, t5, t6, x1);
		let t8 = ceq_r(t7, t0);
		t3 = bsl_r(t2, t8, t3);
	}
	let t9 = live & t3;
	let mut t10: R<8> = t3;
	if any(&t9) {
		let t11 = i90ac1a6ee9ffe6d1(l, lid0, t9, x0, x1);
		t10 = bsl_r(t9, t11, t10);
	}
	res = t10;
	return res;
}

/// `docs_seal`.
pub(super) unsafe fn if0688042dfb22207(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(64u32);
	let t1 = t0 * x1;
	let t2 = splat(32u32);
	let t3 = t2 + t1;
	let t4 = x0 + splat64(320u64);
	let t5 = cat_w(lo(t3), Z8);
	sta_u64(t4, live, t5);
	let t6 = x0 + splat64(328u64);
	let t7 = cat_w(lo(x1), Z8);
	sta_u64(t6, live, t7);
}

/// `phase_ixplace`.
pub(super) unsafe fn if0772efa71be940b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>, x4: R<8>) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z8; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))]);
	x7 = i009f935663b809d0(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i7f46a57c346a0f22(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = live & t7;
	{
		live = live & !t8;
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = t12 * x4;
		let t14 = x3 + t13;
		let t15: R<8> = lo(t14);
		let t16 = t11 + cat_w(t15, Z8);
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x2b.wrapping_add(192u64 as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 32];
		let mut t21y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
		for j in 0..32 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: R<8> = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4)), vld1q_u32(t21x.as_ptr().add(8)), vld1q_u32(t21x.as_ptr().add(12)), vld1q_u32(t21x.as_ptr().add(16)), vld1q_u32(t21x.as_ptr().add(20)), vld1q_u32(t21x.as_ptr().add(24)), vld1q_u32(t21x.as_ptr().add(28))]);
		let t23 = t18 + t22;
		let t24 = splat(40u32);
		let t25 = x7 + t24;
		let t26 = iffbd4ad78b670a46(l, lid0, live, x0, t25, 4u32);
		let t27 = t12 * x6;
		let t28 = t26 + t27;
		let t29: R<8> = lo(t28);
		let t30 = x0 + cat_w(t29, Z8);
		sta_u32(t30, live, t23);
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t9);
		let t34 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36 = t35 * x8;
		let t37 = t34 + t36;
		let t38: R<8> = lo(t37);
		let t39 = t32 + cat_w(t38, Z8);
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, 32u64 as u32);
		let t42: R<8> = lo(t41);
		let t43 = splat(!1u32);
		let t44 = t42 & t43;
		let t45 = splat(48u32);
		let t46 = x7 + t45;
		let t47 = iffbd4ad78b670a46(l, lid0, live, x0, t46, 4u32);
		let t48 = t12 * x6;
		let t49 = t47 + t48;
		let t50: R<8> = lo(t49);
		let t51 = x0 + cat_w(t50, Z8);
		sta_u32(t51, live, t44);
	}
}

/// `rr_string`.
pub(super) unsafe fn if121d2d3b7a6e2ad(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2b: *const u8, x2i: u32) -> R<8> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z8; 4];
	let [mut x3_0, mut x4_0] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i184d4abef49fb8ac(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ia06d7e7037d79df0(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<8> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z8);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<8> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z8);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z8;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		let t31 = iota(x2i);
		let t32 = words8(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words8(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words8(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words8(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words8(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words8(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words8(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 32];
		let t44 = words16(x4_0);
		let t45 = words8(x4_8);
		let t46 = words8(x4_12);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = i489ce089cc686289(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `probe_open`.
pub(super) unsafe fn if30d9c16668a54b2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) {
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
				let t48 = i00526e397d2d571a(l, lid0, t42, t2.as_ptr() as *const u8, 0u32, x5, t47);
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

/// `part_at`.
pub(super) unsafe fn if310d3620c6b14ea(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> [[u8; 24]; 32] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z8; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<8> = lo(t7);
	let t9 = t2 + cat_w(t8, Z8);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = x1 + t14;
	let t16 = t5 * t15;
	let t17 = t13 + t16;
	let t18: R<8> = lo(t17);
	let t19 = t11 + cat_w(t18, Z8);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = t5 * x2_0;
	let t25 = t23 + t24;
	let t26: R<8> = lo(t25);
	let t27 = t21 + cat_w(t26, Z8);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = t5 * x2_4;
	let t33 = t31 + t32;
	let t34: R<8> = lo(t33);
	let t35 = t29 + cat_w(t34, Z8);
	let t36 = lda_u32(t35, live);
	x2_12 = t36 - x2_8;
	let t37 = x2_4 - x2_0;
	x2_16 = t37 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t38 = [[0u8; 24]; 32];
	let t39 = words8(x2_0);
	let t40 = words8(x2_4);
	let t41 = words8(x2_8);
	let t42 = words8(x2_12);
	let t43 = words8(x2_16);
	let t44 = words8(x2_20);
	for j in 0..32 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..32 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `sk_decode_cleared`.
pub(super) unsafe fn if3def19c0e2079d6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	x4 = i1104dab77c5d81e2(l, lid0, live, x0, x1, x2, x3, 1i32 != 0);
	let t0 = !x4;
	let t1 = t0 & live;
	if any(&t1) {
		ie4ca7f581dc0d771(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `keys_of`.
pub(super) unsafe fn if446495c980f9979(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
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
	let mut t3 = live;
	loop {
		let t4 = iota(x0i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 40);
		let t7 = t6 + splat64(24u64);
		let t8 = lda_u32(t7, t3);
		let t9 = splat(x4);
		let t10 = clt_r(t9, t8);
		t3 = t3 & t10;
		if !any(&t3) { break; }
		let t11 = ix_on(t3, t4);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(t3, t1);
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
		x5 = icfac54e6bd717de4(l, lid0, t3, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		let mut t24 = t3;
		loop {
			let t25 = splat(x7);
			let t26 = clt_r(t25, x5);
			let t27 = t26 & x6;
			t24 = t24 & t27;
			if !any(&t24) { break; }
			let t28 = ix_on(t24, t1);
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
			let t40 = lda_u32(t39, t24);
			let t41 = splat(x7);
			let t42 = ceq_r(t40, t41);
			x6 = bsl_r(t24, t42, x6);
			let t43 = t24 & live;
			let t44 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t45 = x3 | x6;
		x3 = bsl_r(t3, t45, x3);
		let t46 = ix_on(t3, t1);
		let t47 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t46, 184);
		let t48 = t47;
		let t49 = splat(1u32);
		let t50 = t47 + t49;
		let t51 = words8(t1);
		stj_u32(t3, t50, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t51[j] as usize * 184));
		let t52: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t53: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t54 = cat_w(lo(t52), lo(t53));
		let t55 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t54;
		let t56 = cat_w(lo(t55), hi(t55));
		let t57: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t48[r])));
		let t58: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t48[r])));
		let t59 = cat_w(t57, t58);
		let t60 = t56 + t59;
		sta_u32(t60, t3, x5);
		let t61 = t3 & live;
		let t62 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t63 = splat(8u32);
	let t64 = cle_r(x2, t63);
	let t65 = !x3;
	let t66 = t64 & t65;
	let t67 = live & t66;
	if any(&t67) {
		x8 = 0u32;
		let mut t68 = t67;
		loop {
			let t69 = splat(x8);
			let t70 = clt_r(t69, x2);
			t68 = t68 & t70;
			if !any(&t68) { break; }
			let t71 = ix_on(t68, t1);
			let t72 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t71, 184);
			let t73: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t74: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t75 = cat_w(lo(t73), lo(t74));
			let t76 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t75;
			let t77 = cat_w(lo(t76), hi(t76));
			let t78: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t72[r])));
			let t79: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t72[r])));
			let t80 = cat_w(t78, t79);
			let t81 = t77 + t80;
			let t82 = t81 + splat64((x8 as u64).wrapping_mul(4u64));
			let t83 = splat(x8);
			sta_u32(t82, t68, t83);
			let t84 = t68 & live;
			let t85 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t86 = ix_on(t67, t1);
		let t87 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t86, 184);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = t87 + t89;
		let t91 = words8(t1);
		stj_u32(t67, t90, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 184));
		let t92: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t93: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t94 = cat_w(lo(t92), lo(t93));
		let t95 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t94;
		let t96 = cat_w(lo(t95), hi(t95));
		let t97: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t88[r])));
		let t98: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t88[r])));
		let t99 = cat_w(t97, t98);
		let t100 = t96 + t99;
		sta_u32(t100, t67, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn if47e88e206054137(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn if484386144fcc1ba(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i7a9e29a833d8aa49(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<8> = t1;
	if any(&t2) {
		let t4 = ied54200dad0485e4(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `merge_segments_items_inner`.
pub(super) unsafe fn if4a6dbd08bf86271(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i16103b4daae2b3ff(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `phase_ranges`.
pub(super) unsafe fn if5114494c755a9fb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z8; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z16; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z8;
	x4 = t0;
	x5 = x3;
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words8(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words8(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words8(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words8(x4);
				t8[j] = x4_j as u32;
				x4 = regs8(t8);
				let mut t9 = words8(x5);
				t9[j] = x5_j as u32;
				x5 = regs8(t9);
				let mut t10 = words8(x6);
				t10[j] = x6_j as u32;
				x6 = regs8(t10);
			}
			break;
		}
		let t11 = iota(x2i);
		let t12: R<8> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t13: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t14;
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t18: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t19 = cat_w(t17, t18);
		let t20 = t16 + t19;
		let t21 = lda_u32(t20, t1);
		let t22 = cge_r(x5, t21);
		t1 = t1 & t22;
		if !any(&t1) { break; }
		let t23: R<8> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t24: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t25;
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t29: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = lda_u32(t31, t1);
		let t33: R<8> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t34: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t1);
		let t43 = t32 * t42;
		let t44 = x6 + t43;
		x6 = bsl_r(t1, t44, x6);
		let t45: R<8> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t46: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t47;
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t51: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t52 = cat_w(t50, t51);
		let t53 = t49 + t52;
		let t54 = lda_u32(t53, t1);
		let t55 = x5 - t54;
		x5 = bsl_r(t1, t55, x5);
		let t56 = x4;
		x4 = x4 - t1;
	}
	let t57 = iota(x2i);
	let t58: R<8> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
	let t59: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t60;
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t64: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t65 = cat_w(t63, t64);
	let t66 = t62 + t65;
	let t67 = lda_u32(t66, live);
	let t68 = x5 * t67;
	x6 = x6 + t68;
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = words8(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = words8(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = words16(x7);
				let mut x7_j: i64 = ((t74[32 + j] as u64) << 32 | t74[j] as u64) as i64;
				let t75 = words16(x8);
				let mut x8_j: i64 = ((t75[32 + j] as u64) << 32 | t75[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t76 = words16(x10);
				let mut x10_j: i64 = ((t76[32 + j] as u64) << 32 | t76[j] as u64) as i64;
				let t77 = words16(x11);
				let mut x11_j: i64 = ((t77[32 + j] as u64) << 32 | t77[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t81 = words16(x7);
				t81[j] = x7_j as u32;
				t81[32 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs16(t81);
				let mut t82 = words16(x8);
				t82[j] = x8_j as u32;
				t82[32 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs16(t82);
				let mut t83 = words16(x10);
				t83[j] = x10_j as u32;
				t83[32 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs16(t83);
				let mut t84 = words16(x11);
				t84[j] = x11_j as u32;
				t84[32 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs16(t84);
			}
			break;
		}
		let t85: R<8> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
		let t86: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t87;
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t91: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t92 = cat_w(t90, t91);
		let t93 = t89 + t92;
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96 = clt_r(t95, t94);
		t69 = t69 & t96;
		if !any(&t69) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 40);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
		let t102 = splat(x9);
		let t103 = x6 + t102;
		let t104 = splat(16u32);
		let t105 = t104 * t103;
		let t106 = t101 + t105;
		let t107: R<8> = lo(t106);
		let t108 = t99 + cat_w(t107, Z8);
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 40);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 40);
		let t113 = splat(x9);
		let t114 = x6 + t113;
		let t115 = t104 * t114;
		let t116 = t112 + t115;
		let t117 = splat(8u32);
		let t118 = t116 + t117;
		let t119: R<8> = lo(t118);
		let t120 = t110 + cat_w(t119, Z8);
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = Z16;
		let t123 = t69 & t121;
		let t124 = t69 & !t121;
		{
			t122 = bsl_w(t123, x10, t122);
		}
		{
			t122 = bsl_w(t124, x7, t122);
		}
		x7 = bsl_w(t69, t122, x7);
		let t125 = lt64s(x8, x11);
		let mut t126 = Z16;
		let t127 = t69 & t125;
		let t128 = t69 & !t125;
		{
			t126 = bsl_w(t127, x11, t126);
		}
		{
			t126 = bsl_w(t128, x8, t126);
		}
		x8 = bsl_w(t69, t126, x8);
		let t129 = t69 & live;
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: R<8> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
	let t132: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = splat64(x2b as usize as u64) + t133;
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t137: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t138 = cat_w(t136, t137);
	let t139 = t135 + t138;
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = t140 + t141;
	x12 = iffbd4ad78b670a46(l, lid0, live, x0, t142, 8u32);
	let t143 = splat(16u32);
	let t144 = t143 * x5;
	let t145 = x12 + t144;
	let t146: R<8> = lo(t145);
	let t147 = x0 + cat_w(t146, Z8);
	sta_u64(t147, live, x7);
	let t148 = t143 * x5;
	let t149 = x12 + t148;
	let t150 = splat(8u32);
	let t151 = t149 + t150;
	let t152: R<8> = lo(t151);
	let t153 = x0 + cat_w(t152, Z8);
	sta_u64(t153, live, x8);
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn if528e33c089893b0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut R<8>);
	return res;
}

/// `n_add`.
pub(super) unsafe fn if641a39680684fdd(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

