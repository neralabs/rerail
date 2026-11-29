//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i0f2685abc2e04998(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [[Z; 8]; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [[Z; 16]; 217];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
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
	x5 = cat_w(lo(x4), [Z; 8]);
	let t2 = add64(x0, x3);
	x6 = lda_u32(t2, live);
	let t3 = add64(x3, splat64(4u64));
	let t4 = add64(x0, t3);
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), [Z; 8]);
	let t5 = add64(x3, splat64(24u64));
	let t6 = add64(x0, t5);
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x7);
	let t8 = splat(63u32);
	let t9 = and_r(t7, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = add64(x29, splat64(18446744073709551615u64));
	let t11 = ge64(x7, splat64(64u64));
	x31 = core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r]));
	x32 = 18446744073709551615u64;
	let t12 = splat(((0i32) as u32));
	let t13 = cne_r(x31, t12);
	let mut t14 = [Z; 16];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t19 = cne_r(x33, t12);
	let t20 = and_r(t19, live);
	if any(&t20) {
		x34 = x8;
		x10 = x34;
	} else {
		let t21 = add64(x3, splat64(48u64));
		let t22 = add64(x0, t21);
		x35 = lda_u32(t22, live);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		x11 = add64(x38, x39);
		let t23 = splat(1u32);
		let t24 = ceq_r(x6, t23);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r]));
		let t25 = cne_r(x40, t12);
		let t26 = and_r(t25, live);
		if any(&t26) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, ((6u64) as u32));
			let t27 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t27), [Z; 8]);
			x44 = shl64(x42, ((3u64) as u32));
			x45 = add64(x11, x44);
			let t28 = add64(x0, x45);
			x46 = lda_u64(t28, live);
			let t29 = add64(x45, splat64(8u64));
			let t30 = add64(x0, t29);
			x47 = lda_u64(t30, live);
			let t31: [uint32x4_t; 8] = lo(x43);
			let t32 = and_r(t31, t8);
			let t33: [uint32x4_t; 8] = lo(t32);
			x48 = shrv64(x46, t33);
			x49 = shl64(x47, ((1u64) as u32));
			x50 = sub64(splat64(63u64), x43);
			let t34: [uint32x4_t; 8] = lo(x50);
			let t35 = and_r(t34, t8);
			let t36: [uint32x4_t; 8] = lo(t35);
			x51 = shlv64(x49, t36);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = x55;
		} else {
			let t37 = splat(3u32);
			let t38 = ceq_r(x6, t37);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r]));
			let t39 = cne_r(x56, t12);
			let t40 = and_r(t39, live);
			if any(&t40) {
				let t41 = add64(x3, splat64(32u64));
				let t42 = add64(x0, t41);
				x57 = lda_u64(t42, live);
				let t43 = add64(x3, splat64(40u64));
				let t44 = add64(x0, t43);
				x14 = lda_u64(t44, live);
				x58 = sar64(x57, ((16i64) as u32));
				let t45 = splat(65535u32);
				let t46 = and_r(lo(x57), t45);
				x59 = cat_w(lo(t46), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, ((16u64) as u32));
				x15 = add64(x60, x62);
				let t47 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r]));
				x16 = mul64(x5, x7);
				let t48 = cne_r(x63, t12);
				let t49 = and_r(t48, live);
				if any(&t49) {
					x64 = 0u64;
					x65 = x64;
					x17 = splat64(x65);
				} else {
					x66 = shr64(x16, ((6u64) as u32));
					let t50 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t50), [Z; 8]);
					x68 = shl64(x66, ((3u64) as u32));
					x69 = add64(x11, x68);
					let t51 = add64(x0, x69);
					x70 = lda_u64(t51, live);
					let t52 = add64(x69, splat64(8u64));
					let t53 = add64(x0, t52);
					x71 = lda_u64(t53, live);
					let t54: [uint32x4_t; 8] = lo(x67);
					let t55 = and_r(t54, t8);
					let t56: [uint32x4_t; 8] = lo(t55);
					x72 = shrv64(x70, t56);
					x73 = shl64(x71, ((1u64) as u32));
					x74 = sub64(splat64(63u64), x67);
					let t57: [uint32x4_t; 8] = lo(x74);
					let t58 = and_r(t57, t8);
					let t59: [uint32x4_t; 8] = lo(t58);
					x75 = shlv64(x73, t59);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = x78;
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = x82;
			} else {
				let t60 = splat(2u32);
				let t61 = ceq_r(x6, t60);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r]));
				let t62 = cne_r(x83, t12);
				let t63 = and_r(t62, live);
				if any(&t63) {
					let t64 = add64(x3, splat64(12u64));
					let t65 = add64(x0, t64);
					x84 = lda_u32(t65, live);
					x19 = cat_w(lo(x84), [Z; 8]);
					x85 = 1u64;
					let t66: [uint32x4_t; 8] = lo(x19);
					let t67 = and_r(t66, t8);
					let t68: [uint32x4_t; 8] = lo(t67);
					x86 = shlv64(splat64(x85), t68);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t69 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r]));
					x89 = 18446744073709551615u64;
					let t70 = cne_r(x88, t12);
					let mut t71 = [Z; 16];
					let t72 = and_r(live, t70);
					let t73 = bic_r(live, t70);
					{
						let t74 = splat64(x89);
						t71 = bsl_w(t72, t74, t71);
					}
					{
						t71 = bsl_w(t73, x87, t71);
					}
					x20 = t71;
					let t75 = add64(x3, splat64(16u64));
					let t76 = add64(x0, t75);
					x90 = lda_u32(t76, live);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t77 = add64(x3, splat64(56u64));
					let t78 = add64(x0, t77);
					x92 = lda_u32(t78, live);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					x21 = add64(x95, x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					let mut t79 = live;
					let mut t80 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t81 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t79 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t79[r], t80[r]), t81[r]));
						if !(any(&t79)) { break; }
						let mut t82 = [Z; 8];
						let t83 = sub64(x23, x22);
						x25 = bsl_w(t79, t83, x25);
						let t84 = lt64(splat64(1u64), x25);
						x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t84[r]));
						let t85 = cne_r(x100, t12);
						let t86 = and_r(t85, t79);
						if any(&t86) {
							let t87 = shr64(x25, ((1u64) as u32));
							x101 = bsl_w(t79, t87, x101);
							let t88 = add64(x22, x101);
							x102 = bsl_w(t79, t88, x102);
							let t89 = mul64(x102, x19);
							x103 = bsl_w(t79, t89, x103);
							let t90 = shr64(x103, ((6u64) as u32));
							x104 = bsl_w(t79, t90, x104);
							let t91 = and_r(lo(x103), t8);
							let t92 = cat_w(lo(t91), [Z; 8]);
							x105 = bsl_w(t79, t92, x105);
							let t93 = shl64(x104, ((3u64) as u32));
							x106 = bsl_w(t79, t93, x106);
							let t94 = add64(x21, x106);
							x107 = bsl_w(t79, t94, x107);
							let t95 = add64(x0, x107);
							let t96 = lda_u64(t95, t79);
							x108 = bsl_w(t79, t96, x108);
							let t97 = add64(x107, splat64(8u64));
							let t98 = add64(x0, t97);
							let t99 = lda_u64(t98, t79);
							x109 = bsl_w(t79, t99, x109);
							let t100: [uint32x4_t; 8] = lo(x105);
							let t101 = and_r(t100, t8);
							let t102: [uint32x4_t; 8] = lo(t101);
							let t103 = shrv64(x108, t102);
							x110 = bsl_w(t79, t103, x110);
							let t104 = shl64(x109, ((1u64) as u32));
							x111 = bsl_w(t79, t104, x111);
							let t105 = sub64(splat64(63u64), x105);
							x112 = bsl_w(t79, t105, x112);
							let t106: [uint32x4_t; 8] = lo(x112);
							let t107 = and_r(t106, t8);
							let t108: [uint32x4_t; 8] = lo(t107);
							let t109 = shlv64(x111, t108);
							x113 = bsl_w(t79, t109, x113);
							let t110 = orr_r(x110, x113);
							x114 = bsl_w(t79, t110, x114);
							let t111 = and_r(x114, x20);
							x115 = bsl_w(t79, t111, x115);
							let t112 = ge64(x5, x115);
							let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r]));
							x116 = bsl_r(t79, t113, x116);
							let t114 = cne_r(x116, t12);
							let mut t115 = [Z; 16];
							let t116 = and_r(t79, t114);
							let t117 = bic_r(t79, t114);
							{
								t115 = bsl_w(t116, x102, t115);
							}
							{
								t115 = bsl_w(t117, x22, t115);
							}
							x117 = bsl_w(t79, t115, x117);
							let t118 = cne_r(x116, t12);
							let mut t119 = [Z; 16];
							let t120 = and_r(t79, t118);
							let t121 = bic_r(t79, t118);
							{
								t119 = bsl_w(t120, x23, t119);
							}
							{
								t119 = bsl_w(t121, x102, t119);
							}
							x118 = bsl_w(t79, t119, x118);
							x119 = bsl_w(t79, x117, x119);
							x120 = bsl_w(t79, x118, x120);
							x22 = bsl_w(t79, x119, x22);
							x23 = bsl_w(t79, x120, x23);
							t82 = orr_r(t82, t79);
						} else {
							x121 = bsl_w(t79, x22, x121);
							x24 = bsl_w(t79, x121, x24);
							t80 = orr_r(t80, t79);
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, ((6u64) as u32));
					let t122 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t122), [Z; 8]);
					x125 = shl64(x123, ((3u64) as u32));
					x126 = add64(x11, x125);
					let t123 = add64(x0, x126);
					x127 = lda_u64(t123, live);
					let t124 = add64(x126, splat64(8u64));
					let t125 = add64(x0, t124);
					x128 = lda_u64(t125, live);
					let t126: [uint32x4_t; 8] = lo(x124);
					let t127 = and_r(t126, t8);
					let t128: [uint32x4_t; 8] = lo(t127);
					x129 = shrv64(x127, t128);
					x130 = shl64(x128, ((1u64) as u32));
					x131 = sub64(splat64(63u64), x124);
					let t129: [uint32x4_t; 8] = lo(x131);
					let t130 = and_r(t129, t8);
					let t131: [uint32x4_t; 8] = lo(t130);
					x132 = shlv64(x130, t131);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = x136;
				} else {
					let t132 = splat(5u32);
					let t133 = ceq_r(x6, t132);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t133[r]));
					let t134 = cne_r(x137, t12);
					let t135 = and_r(t134, live);
					if any(&t135) {
						let t136 = add64(x3, splat64(12u64));
						let t137 = add64(x0, t136);
						x138 = lda_u32(t137, live);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t138: [uint32x4_t; 8] = lo(x139);
						let t139 = and_r(t138, t8);
						let t140: [uint32x4_t; 8] = lo(t139);
						x141 = shlv64(splat64(x140), t140);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t141 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t141[r]));
						x144 = 18446744073709551615u64;
						let t142 = cne_r(x143, t12);
						let mut t143 = [Z; 16];
						let t144 = and_r(live, t142);
						let t145 = bic_r(live, t142);
						{
							let t146 = splat64(x144);
							t143 = bsl_w(t144, t146, t143);
						}
						{
							t143 = bsl_w(t145, x142, t143);
						}
						x145 = t143;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, ((6u64) as u32));
						let t147 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t147), [Z; 8]);
						x149 = shl64(x147, ((3u64) as u32));
						x150 = add64(x11, x149);
						let t148 = add64(x0, x150);
						x151 = lda_u64(t148, live);
						let t149 = add64(x150, splat64(8u64));
						let t150 = add64(x0, t149);
						x152 = lda_u64(t150, live);
						let t151: [uint32x4_t; 8] = lo(x148);
						let t152 = and_r(t151, t8);
						let t153: [uint32x4_t; 8] = lo(t152);
						x153 = shrv64(x151, t153);
						x154 = shl64(x152, ((1u64) as u32));
						x155 = sub64(splat64(63u64), x148);
						let t154: [uint32x4_t; 8] = lo(x155);
						let t155 = and_r(t154, t8);
						let t156: [uint32x4_t; 8] = lo(t155);
						x156 = shlv64(x154, t156);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t157 = add64(x3, splat64(56u64));
						let t158 = add64(x0, t157);
						x159 = lda_u32(t158, live);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, ((6u64) as u32));
						let t159 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t159), [Z; 8]);
						x168 = shl64(x166, ((3u64) as u32));
						x169 = add64(x164, x168);
						let t160 = add64(x0, x169);
						x170 = lda_u64(t160, live);
						let t161 = add64(x169, splat64(8u64));
						let t162 = add64(x0, t161);
						x171 = lda_u64(t162, live);
						let t163: [uint32x4_t; 8] = lo(x167);
						let t164 = and_r(t163, t8);
						let t165: [uint32x4_t; 8] = lo(t164);
						x172 = shrv64(x170, t165);
						x173 = shl64(x171, ((1u64) as u32));
						x174 = sub64(splat64(63u64), x167);
						let t166: [uint32x4_t; 8] = lo(x174);
						let t167 = and_r(t166, t8);
						let t168: [uint32x4_t; 8] = lo(t167);
						x175 = shlv64(x173, t168);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = x179;
					} else {
						let t169 = add64(x3, splat64(12u64));
						let t170 = add64(x0, t169);
						x180 = lda_u32(t170, live);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t171: [uint32x4_t; 8] = lo(x181);
						let t172 = and_r(t171, t8);
						let t173: [uint32x4_t; 8] = lo(t172);
						x183 = shlv64(splat64(x182), t173);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t174 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t174[r]));
						x186 = 18446744073709551615u64;
						let t175 = cne_r(x185, t12);
						let mut t176 = [Z; 16];
						let t177 = and_r(live, t175);
						let t178 = bic_r(live, t175);
						{
							let t179 = splat64(x186);
							t176 = bsl_w(t177, t179, t176);
						}
						{
							t176 = bsl_w(t178, x184, t176);
						}
						x187 = t176;
						let t180 = add64(x3, splat64(16u64));
						let t181 = add64(x0, t180);
						x188 = lda_u32(t181, live);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t182 = add64(x3, splat64(56u64));
						let t183 = add64(x0, t182);
						x190 = lda_u32(t183, live);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, ((6u64) as u32));
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, ((6u64) as u32));
						x201 = shr64(x5, ((7u64) as u32));
						x202 = mul64(x201, x7);
						x203 = shr64(x202, ((6u64) as u32));
						let t184 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t184), [Z; 8]);
						x205 = shl64(x203, ((3u64) as u32));
						x206 = add64(x195, x205);
						let t185 = add64(x0, x206);
						x207 = lda_u64(t185, live);
						let t186 = add64(x206, splat64(8u64));
						let t187 = add64(x0, t186);
						x208 = lda_u64(t187, live);
						let t188: [uint32x4_t; 8] = lo(x204);
						let t189 = and_r(t188, t8);
						let t190: [uint32x4_t; 8] = lo(t189);
						x209 = shrv64(x207, t190);
						x210 = shl64(x208, ((1u64) as u32));
						x211 = sub64(splat64(63u64), x204);
						let t191: [uint32x4_t; 8] = lo(x211);
						let t192 = and_r(t191, t8);
						let t193: [uint32x4_t; 8] = lo(t192);
						x212 = shlv64(x210, t193);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, ((6u64) as u32));
						let t194 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t194), [Z; 8]);
						x219 = shl64(x217, ((3u64) as u32));
						x220 = add64(x195, x219);
						let t195 = add64(x0, x220);
						x221 = lda_u64(t195, live);
						let t196 = add64(x220, splat64(8u64));
						let t197 = add64(x0, t196);
						x222 = lda_u64(t197, live);
						let t198: [uint32x4_t; 8] = lo(x218);
						let t199 = and_r(t198, t8);
						let t200: [uint32x4_t; 8] = lo(t199);
						x223 = shrv64(x221, t200);
						x224 = shl64(x222, ((1u64) as u32));
						x225 = sub64(splat64(63u64), x218);
						let t201: [uint32x4_t; 8] = lo(x225);
						let t202 = and_r(t201, t8);
						let t203: [uint32x4_t; 8] = lo(t202);
						x226 = shlv64(x224, t203);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t204 = splat(127u32);
						let t205 = and_r(lo(x228), t204);
						x229 = cat_w(lo(t205), [Z; 8]);
						x230 = shr64(x228, ((7u64) as u32));
						let t206 = and_r(lo(x5), t204);
						x231 = cat_w(lo(t206), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t207: [uint32x4_t; 8] = lo(x229);
						let t208 = and_r(t207, t8);
						let t209: [uint32x4_t; 8] = lo(t208);
						x235 = shlv64(splat64(x234), t209);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t210 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t210[r]));
						x238 = 18446744073709551615u64;
						let t211 = cne_r(x237, t12);
						let mut t212 = [Z; 16];
						let t213 = and_r(live, t211);
						let t214 = bic_r(live, t211);
						{
							let t215 = splat64(x238);
							t212 = bsl_w(t213, t215, t212);
						}
						{
							t212 = bsl_w(t214, x236, t212);
						}
						x239 = t212;
						x240 = shr64(x233, ((6u64) as u32));
						let t216 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t216), [Z; 8]);
						x242 = shl64(x240, ((3u64) as u32));
						x243 = add64(x11, x242);
						let t217 = add64(x0, x243);
						x244 = lda_u64(t217, live);
						let t218 = add64(x243, splat64(8u64));
						let t219 = add64(x0, t218);
						x245 = lda_u64(t219, live);
						let t220: [uint32x4_t; 8] = lo(x241);
						let t221 = and_r(t220, t8);
						let t222: [uint32x4_t; 8] = lo(t221);
						x246 = shrv64(x244, t222);
						x247 = shl64(x245, ((1u64) as u32));
						x248 = sub64(splat64(63u64), x241);
						let t223: [uint32x4_t; 8] = lo(x248);
						let t224 = and_r(t223, t8);
						let t225: [uint32x4_t; 8] = lo(t224);
						x249 = shlv64(x247, t225);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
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

/// `change_rows_change_inner`.
#[inline(never)]
pub(super) unsafe fn i0f2d5737d0915c1c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(0u64);
	ic5231f0034938e07(l, lid0, arg0, arg2, ((0i32) != 0), t18, t21, t22, x9, x10, arg8, arg8_x7);
}

/// `clif_t_ld`.
#[inline(never)]
pub(super) unsafe fn i107bf8d4a6a77064(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1: [uint32x4_t; 8] = lo(x2);
	let t2 = add64(cat_w(t0, [Z; 8]), cat_w(t1, [Z; 8]));
	x4 = i2e0e4e6c9f86c73e(l, lid0, live, x0, t2, x3);
	let t3: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = ia309bdc976f74080(l, lid0, live, (8u32).wrapping_mul(x3));
		t3 = and_r(x4, splat64(t4));
	}
	res = t3;
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn i10aa12d03c3afb1b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = add64(x0, splat64(8u64));
	let t5: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = add64(x0, splat64(32u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_8 = ieeaa495cb2751c60(l, lid0, live, t6, t7, x1);
	let t9 = add64(x0, splat64(8u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = add64(x0, splat64(32u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_12 = ie953d231643409a4(l, lid0, live, t11, t12, x1);
	x2_16 = ((0i32) != 0);
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8)); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `order_fences_inner`.
#[inline(never)]
pub(super) unsafe fn i12dd9a9a4c3b69b1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t15, 128);
		let t17 = splat(4u32);
		let t18 = mul_r(t17, x9);
		let t19 = splat(64u32);
		let t20 = mul_r(t18, t19);
		let t21 = add_r(t16, t20);
		let t22: [uint32x4_t; 8] = lo(t21);
		let t23 = add64(x11, cat_w(t22, [Z; 8]));
		let t24 = lda_u32(t23, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((((t10.as_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t25, 128);
		let t27 = ib7a7274d68be2431(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, t24, t26);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t28, 128);
		let t30 = splat(8u32);
		let t31 = mul_r(t30, x9);
		let t32 = add_r(t29, t31);
		let t33: [uint32x4_t; 8] = lo(t32);
		let t34 = add64(x11, cat_w(t33, [Z; 8]));
		sta_u64(t34, live, t27);
	}
}

/// `semi_key`.
#[inline(never)]
pub(super) unsafe fn i1371b0e2a0aca0a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ((1i32) != 0);
	let t1 = if9b7e25ca1a040eb(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = and_r(live, t1);
	{
		let t3 = splat(((1i32) as u32));
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = ((0i32) != 0);
		let t5 = if9b7e25ca1a040eb(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = [Z; 8];
		let t7 = and_r(live, t5);
		let t8 = bic_r(live, t5);
		{
			let t9 = splat(((-1i32) as u32));
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(((0i32) as u32));
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_pass_scan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i13cdeb9911eb31fd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = iabf8a19d797feadd(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i148ff26f8f4f67a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 4160);
	i54d201653c56da02(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 4160);
	res = i29bf871469ed5a6c(l, lid0, live, t4, x1, x2);
	return res;
}

/// `k0_pass_stmts_items_inner`.
#[inline(never)]
pub(super) unsafe fn i149c4cb88295ac85(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ib8123dbe4e282ffc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `cache_open_open_items_n`.
#[inline(always)]
pub(super) unsafe fn i14fa43374e97afce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_claim_rows`.
#[inline(never)]
pub(super) unsafe fn i1534d545a4e03154(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [[Z; 8]; 9];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = add_r(x3, t0);
	let t1 = splat(8u32);
	let t2 = add_r(x5, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	x6 = lda_u32(t4, live);
	let t5 = splat(20u32);
	let t6 = add_r(x5, t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	x7 = lda_u32(t8, live);
	let t9 = splat(24u32);
	let t10 = add_r(x5, t9);
	x8 = i1983d2922802057f(l, lid0, live, x0, t10, 8u32);
	let t11 = splat(12u32);
	let t12 = add_r(x5, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x0, cat_w(t13, [Z; 8]));
	x9 = lda_u32(t14, live);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i530af99b2357cceb(l, lid0, t15, x9, x6);
		let t17: [uint32x4_t; 8] = lo(x4);
		let t18 = lt64(t16, cat_w(t17, [Z; 8]));
		t15 = and_r(t15, t18);
		if !(any(&t15)) { break; }
		let t19 = ie60d4b65558cb02c(l, lid0, t15, x9, x6);
		x10 = lo(t19);
		x11 = 0u32;
		let mut t20 = t15;
		loop {
			// Lanes part: each its own rounds.
			let t21 = splat(x11);
			let t22 = clt_r(t21, x7);
			t20 = and_r(t20, t22);
			if !(any(&t20)) { break; }
			let t23 = splat((x11).wrapping_mul(776u32));
			x12 = add_r(x8, t23);
			let t24 = [Z; 8];
			let t25 = add_r(x12, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			let t28 = lda_u32(t27, t20);
			x13 = mul_r(x10, t28);
			let t29 = splat(16384u32);
			let t30 = cge_r(x13, t29);
			let mut t31 = [Z; 8];
			let t32 = and_r(t20, t30);
			let t33 = bic_r(t20, t30);
			{
				t31 = bsl_r(t32, t29, t31);
			}
			{
				let t34 = splat(64u32);
				t31 = bsl_r(t33, t34, t31);
			}
			x14 = i97468fdabc6304b3(l, lid0, t20, arg5, x2, x13, t31);
			let t35 = splat(4294967295u32);
			let t36 = ceq_r(x14, t35);
			let t37 = and_r(t20, t36);
			{
				let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t20, live);
			if any(&t39) {
				let t40: [uint32x4_t; 8] = lo(x14);
				let t41: [uint32x4_t; 8] = lo(x12);
				let t42 = sub64(cat_w(t40, [Z; 8]), cat_w(t41, [Z; 8]));
				let t43 = add_r(x12, t1);
				let t44 = mul_r(t1, x9);
				let t45 = add_r(t43, t44);
				let t46: [uint32x4_t; 8] = lo(t45);
				let t47 = add64(x0, cat_w(t46, [Z; 8]));
				sta_u64(t47, t39, t42);
			}
			let t48 = and_r(t20, live);
			let t49 = x11;
			x11 = (x11).wrapping_add(1u32);
			t20 = and_r(t20, live);
		}
		let t50 = and_r(t15, live);
		if any(&t50) {
			let t51 = splat(1u32);
			let t52 = add_r(x9, t51);
			let t53 = add_r(x5, t11);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = add64(x0, cat_w(t54, [Z; 8]));
			sta_u32(t55, t50, t52);
			let t56 = add_r(x9, t51);
			let t57 = i530af99b2357cceb(l, lid0, t50, t56, x6);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = splat(4u32);
			let t60 = add_r(x5, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			sta_u32(t62, t50, t58);
		}
		let t63 = and_r(t15, live);
		let t64 = splat(1u32);
		let t65 = add_r(x9, t64);
		let t66 = x9;
		x9 = t65;
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t67 = [Z; 8];
		let t68 = add_r(x5, t67);
		let t69: [uint32x4_t; 8] = lo(t68);
		let t70 = add64(x0, cat_w(t69, [Z; 8]));
		let t71 = lda_u32(t70, live);
		let t72 = add_r(t71, x4);
		sta_u32(t70, live, t72);
		let t73 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_in`.
#[inline(never)]
pub(super) unsafe fn i1556cbaea1f1b6d9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [[Z; 8]; 2];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x3_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x3_0, live);
	let t1 = [Z; 8];
	x3_8 = t1;
	x3_12 = t1;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	let t2 = addrs_w(x3_0, live);
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = ((0i32) != 0);
	let mut t3 = [[0u8; 24]; 32];
	let t4 = words16(x3_0);
	let t5 = words8(x3_8);
	let t6 = words8(x3_12);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8)); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_number`.
#[inline(never)]
pub(super) unsafe fn i15dd7f3f1bb8c2aa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i93348e91ec15e7a7(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	{
		let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = add64(splat64(((x0b) as usize as u64)), t13);
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = ibf2760d840ca6527(l, lid0, live, t15, x1);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		x3_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t18, 24);
		let t19 = addrs_w(x3_0, live);
		let t20 = ix_on(live, t17);
		x3_8 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 24);
		let t21 = ix_on(live, t17);
		x3_12 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(12) as *const u8, t21, 24);
		x4 = x3_8;
		let t22 = clt_r(x4, x3_12);
		let t23: [uint32x4_t; 8] = lo(x4);
		let t24 = add64(x3_0, cat_w(t23, [Z; 8]));
		let t25 = lda_u8(t24, live);
		let t26 = splat(((45i32) as u32));
		let t27 = ceq_r(t25, t26);
		x5 = and_r(t22, t27);
		let t28 = clt_r(x4, x3_12);
		let t29: [uint32x4_t; 8] = lo(x4);
		let t30 = add64(x3_0, cat_w(t29, [Z; 8]));
		let t31 = lda_u8(t30, live);
		let t32 = ceq_r(t31, t26);
		let t33: [uint32x4_t; 8] = lo(x4);
		let t34 = add64(x3_0, cat_w(t33, [Z; 8]));
		let t35 = lda_u8(t34, live);
		let t36 = splat(((43i32) as u32));
		let t37 = ceq_r(t35, t36);
		let t38 = orr_r(t32, t37);
		let t39 = and_r(t28, t38);
		let t40 = and_r(live, t39);
		{
			let t41 = x4;
			x4 = sub_r(x4, t40);
		}
		let t42 = ceq_r(x4, x3_12);
		let t43 = and_r(live, t42);
		{
			let t44 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t43, t44, res);
			live = bic_r(live, t43);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t45 = [Z; 16];
			let t46 = and_r(live, x5);
			let t47 = bic_r(live, x5);
			{
				let t48 = splat64(9223372036854775808u64);
				t45 = bsl_w(t46, t48, t45);
			}
			{
				let t49 = splat64(9223372036854775807u64);
				t45 = bsl_w(t47, t49, t45);
			}
			x7 = t45;
			let mut t50 = live;
			loop {
				// Lanes part: each its own rounds.
				let t51 = clt_r(x4, x3_12);
				t50 = and_r(t50, t51);
				if !(any(&t50)) { break; }
				let t52: [uint32x4_t; 8] = lo(x4);
				let t53 = add64(x3_0, cat_w(t52, [Z; 8]));
				let t54 = lda_u8(t53, t50);
				let t55 = splat(48u32);
				x8 = sub_r(t54, t55);
				let t56 = splat(9u32);
				let t57 = cgt_r(x8, t56);
				let t58: [uint32x4_t; 8] = lo(x8);
				let t59 = sub64(x7, cat_w(t58, [Z; 8]));
				let t60 = splat(10u32);
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[8]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(4), t59[1]); vst1q_u32(t61xh.as_mut_ptr().add(4), t59[9]); vst1q_u32(t61yl.as_mut_ptr().add(4), t60[1]); vst1q_u32(t61yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(8), t59[2]); vst1q_u32(t61xh.as_mut_ptr().add(8), t59[10]); vst1q_u32(t61yl.as_mut_ptr().add(8), t60[2]); vst1q_u32(t61yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(12), t59[3]); vst1q_u32(t61xh.as_mut_ptr().add(12), t59[11]); vst1q_u32(t61yl.as_mut_ptr().add(12), t60[3]); vst1q_u32(t61yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(16), t59[4]); vst1q_u32(t61xh.as_mut_ptr().add(16), t59[12]); vst1q_u32(t61yl.as_mut_ptr().add(16), t60[4]); vst1q_u32(t61yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(20), t59[5]); vst1q_u32(t61xh.as_mut_ptr().add(20), t59[13]); vst1q_u32(t61yl.as_mut_ptr().add(20), t60[5]); vst1q_u32(t61yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(24), t59[6]); vst1q_u32(t61xh.as_mut_ptr().add(24), t59[14]); vst1q_u32(t61yl.as_mut_ptr().add(24), t60[6]); vst1q_u32(t61yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(28), t59[7]); vst1q_u32(t61xh.as_mut_ptr().add(28), t59[15]); vst1q_u32(t61yl.as_mut_ptr().add(28), t60[7]); vst1q_u32(t61yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
				let t62: [uint32x4_t; 8] = [vld1q_u32(t61xl.as_ptr().add(0)), vld1q_u32(t61xl.as_ptr().add(4)), vld1q_u32(t61xl.as_ptr().add(8)), vld1q_u32(t61xl.as_ptr().add(12)), vld1q_u32(t61xl.as_ptr().add(16)), vld1q_u32(t61xl.as_ptr().add(20)), vld1q_u32(t61xl.as_ptr().add(24)), vld1q_u32(t61xl.as_ptr().add(28))];
				let t63: [uint32x4_t; 8] = [vld1q_u32(t61xh.as_ptr().add(0)), vld1q_u32(t61xh.as_ptr().add(4)), vld1q_u32(t61xh.as_ptr().add(8)), vld1q_u32(t61xh.as_ptr().add(12)), vld1q_u32(t61xh.as_ptr().add(16)), vld1q_u32(t61xh.as_ptr().add(20)), vld1q_u32(t61xh.as_ptr().add(24)), vld1q_u32(t61xh.as_ptr().add(28))];
				let t64 = cat_w(t62, t63);
				let t65 = lt64(t64, x6);
				let t66 = orr_r(t57, t65);
				let t67 = and_r(t50, t66);
				{
					let t68 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t67, t68, res);
					live = bic_r(live, t67);
				}
				let t69 = and_r(t50, live);
				if any(&t69) {
					let t70 = mul64(x6, splat64(10u64));
					let t71: [uint32x4_t; 8] = lo(x8);
					let t72 = add64(t70, cat_w(t71, [Z; 8]));
					x6 = bsl_w(t69, t72, x6);
				}
				let t73 = and_r(t50, live);
				let t74 = splat(1u32);
				let t75 = add_r(x4, t74);
				let t76 = x4;
				x4 = t75;
				t50 = and_r(t50, live);
			}
			if any(&live) {
				let mut t77 = [Z; 16];
				let t78 = and_r(live, x5);
				let t79 = bic_r(live, x5);
				{
					let t80 = sub64(splat64(0u64), x6);
					t77 = bsl_w(t78, t80, t77);
				}
				{
					t77 = bsl_w(t79, x6, t77);
				}
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t77, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t81 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(live, t81, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `semi_change_semi_inner`.
#[inline(never)]
pub(super) unsafe fn i161581ada85a6983(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(((arg0) as usize as u64));
	let t23 = splat((arg1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t22, t23);
	ic5231f0034938e07(l, lid0, arg0, arg2, ((1i32) != 0), t18, t21, t24, x9, x10, arg8, arg8_x7);
}

/// `cache_index_room`.
#[inline(never)]
pub(super) unsafe fn i161a2983fb23b35a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t1 = splat(2u32);
	x1 = mul_r(t1, t0);
	let t2 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t8);
		let t13 = splat(32u32);
		let t14 = add_r(t13, t12);
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = [Z; 8];
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `same_cols`.
#[inline(never)]
pub(super) unsafe fn i1677570950f7ca94(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	x6 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x6) < (x5)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = splat64(((arg0) as usize as u64));
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = i31500248dace010b(l, lid0, t0, t2, t3, x2, t4);
		let t6 = splat(x6);
		let t7 = i660936b70cfa89db(l, lid0, t0, x3, x4, t6);
		let t8 = ne64(t5, t7);
		let t9 = and_r(t0, t8);
		{
			let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t0, live);
		let t12 = x6;
		x6 = (x6).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t13 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = bic_r(live, live);
	}
	res
}

/// `order_passes_inner`.
#[inline(never)]
pub(super) unsafe fn i1680d5106bc213c2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t15, 128);
		let t17 = i3473e545efdb0029(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t18 = i1e8991396e1139c2(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t19, 128);
		i88cdb09171a18ce2(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, x11, t16, x11, t17, t18, t20, x9);
	}
}

/// `clif_f16_columns`.
#[inline(always)]
pub(super) unsafe fn i1764ee3f651ceb98(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = (20u32).wrapping_add((4u32).wrapping_mul(x2));
	res = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `drop_parts_drop_items_inner`.
#[inline(never)]
pub(super) unsafe fn i17ba0038f5a38762(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i83f6766475c279f2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_width`.
#[inline(always)]
pub(super) unsafe fn i17bbadc2c6bf636e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i93ea146c657b2597(l, lid0, live, x0, x1, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `ord_of`.
#[inline(never)]
pub(super) unsafe fn i17c8142644adf382(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = if7427150a26a82ee(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i6521578ba54439a8(l, lid0, live, t3, t4);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u32(live, t7, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (((((x3_0).wrapping_shr(((((16u32).wrapping_mul(x6)) as u64)) as u32)) as u32)) & (65535u32));
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words8(t8);
		stj_u32(live, t11, |j| ((((x5.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words8(t8);
	stj_u32(live, t14, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = i941f9256f4985a15(l, lid0, live, x4, x3_12, (x5.as_mut_ptr() as *const u8), 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t20 = words8(t8);
	stj_u8(live, t19, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((120u64) as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t23, 128);
	let t25 = sub_r(t22, t24);
	let t26 = words8(t8);
	stj_u32(live, t25, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = add_r(t28, t29);
	let t31 = splat(1u32);
	let t32 = sub_r(t30, t31);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6)));
	let t34 = words8(t8);
	stj_u32(live, t33, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = add64(x4, splat64(352u64));
	let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((352u64) as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: [uint32x4_t; 8] = lo(t37);
	let t39 = splat(384u32);
	let t40 = add_r(t39, t38);
	let t41 = words8(t8);
	stj_u32(live, t40, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = add_r(t43, t44);
	let t46 = words8(t8);
	stj_u32(live, t45, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = mul_r(t51, t50);
	let t53 = splat(7u32);
	let t54 = add_r(t52, t53);
	let t55 = splat(!(7u32));
	let t56 = and_r(t54, t55);
	let t57 = add_r(t48, t56);
	let t58 = words8(t8);
	stj_u32(live, t57, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = mul_r(t63, t62);
	let t65 = add_r(t60, t64);
	let t66 = words8(t8);
	stj_u32(live, t65, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = add_r(t68, t69);
	let t71 = words8(t8);
	stj_u32(live, t70, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn i17e22a8f5e1d9a31(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i4f121740ae25353c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = i6521578ba54439a8(l, lid0, live, x0, x3);
		x4 = i66a69016fa22d1f9(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = if8422deec4cd9356(l, lid0, t5, x0, x5);
			let t8 = i43a9ad33dbdaf5af(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
			let t9 = and_r(t5, t8);
			{
				let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = bic_r(live, t9);
			}
			let t11 = and_r(t5, live);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t13, 64);
			}
			let t14 = and_r(t5, live);
			t5 = and_r(t5, live);
		}
		if any(&live) {
			let t15 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `delta_sort_again`.
#[inline(never)]
pub(super) unsafe fn i1841cd4003c69111(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = and_r(t2, live);
	if any(&t3) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = mul_r(t4, x3);
	let t6: [uint32x4_t; 8] = lo(x1);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = add_r(x1, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(x0, cat_w(t10, [Z; 8]));
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = eor_r(t12, t13);
	sta_u32(t11, live, t14);
	let t15 = mul_r(t4, x3);
	res = clt_r(t15, x2);
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i1981fef19e15b130(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 24);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = idda34571213891e4(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !(any(&t10)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t17 = splat(8u32);
			let t18 = mul_r(t17, t16);
			let t19: [uint32x4_t; 8] = lo(t15);
			let t20: [uint32x4_t; 8] = lo(t18);
			let t21 = shlv64(cat_w(t19, [Z; 8]), t20);
			let t22 = orr_r(x2, t21);
			x2 = bsl_w(t10, t22, x2);
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = and_r(t10, t25);
			{
				let t27 = ia858903c87028707(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = ia858903c87028707(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = ia858903c87028707(l, lid0, live, x1, t35);
	return res;
}

/// `span_at`.
#[inline(never)]
pub(super) unsafe fn i1983d2922802057f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(!((x2).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(x1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(((((x2) as i64)) as u64)));
	let t7: [uint32x4_t; 8] = lo(t1);
	let t8 = add64(cat_w(t7, [Z; 8]), t6);
	res = lo(t8);
	return res;
}

/// `consolidate_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1a192717181a11e4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = ib41bc70139ba6a39(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `refused`.
#[inline(never)]
pub(super) unsafe fn i1a6450ccb336631b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	res = cne_r(t4, t5);
	return res;
}

/// `merge_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i1a8c1dec7d507172(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `src_arity`.
#[inline(always)]
pub(super) unsafe fn i1b542b302d69b857(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_sign`.
#[inline(never)]
pub(super) unsafe fn i1bcaf7f851e93a68(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	res = lda_u32(t6, live);
	return res;
}

/// `cand_key`.
#[inline(never)]
pub(super) unsafe fn i1c01ab36a75d9f60(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t1, 24);
	let t3 = clt_r(x4, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	if any(&t5) {
		let t7: [uint32x4_t; 8];
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words8(x4);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat(t9[j]);
				let t13 = i38eed6c52917b556(l, lid0, splat(u32::MAX), arg0, (x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(24)), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs8(t10);
		} else {
			t7 = i978453dceee00dc1(l, lid0, t5, arg0, x1b, x1i, x4);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t14 = splat(4294967295u32);
		t4 = bsl_r(t6, t14, t4);
	}
	x6 = t4;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x6, t15);
	let mut t17 = [Z; 8];
	let t18 = and_r(live, t16);
	let t19 = bic_r(live, t16);
	{
		let t20 = splat(((0i32) as u32));
		t17 = bsl_r(t18, t20, t17);
	}
	if any(&t19) {
		let t21 = i1371b0e2a0aca0a1(l, lid0, t19, arg0, x2, x3, x6, &mut (*x5));
		t17 = bsl_r(t19, t21, t17);
	}
	res = t17;
	return res;
}

/// `consolidate_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn i1c8e1491e0aec0ff(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t4 = live;
			loop {
				// Lanes part: each its own rounds.
				let t5 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t4 = and_r(t4, t5);
				if !(any(&t4)) { break; }
				let mut t6 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t7: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
				if !t7 {
					t7 = i1cf5822ae9a62d6d(l, lid0, t4, x9);
				}
				if t7 {
					ib0c3144fc9ed2ef8(l, lid0, t4, x8, x3, t1);
					t6 = orr_r(t6, t4);
				}
				let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t4[r], live[r]), t6[r]));
				if any(&t8) {
					let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = i983e54ea43d92f2a(l, lid0, t4, arg0, t9, t10, x3, t11, t12);
					let mut t13 = [Z; 8];
					let t14 = and_r(t4, x10);
					let t15 = bic_r(t4, x10);
					{
						let t16 = splat(1u32);
						t13 = bsl_r(t14, t16, t13);
					}
					{
						t13 = bsl_r(t15, t1, t13);
					}
					let t17 = bits(&t4);
					if t17 != 0 {
					    let j = 31 - t17.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t13)[j]);
					}
					let t18 = and_r(x10, t4);
					if any(&t18) {
						if any(&t4) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t19 = [Z; 8];
					let t20 = and_r(t4, x10);
					let t21 = bic_r(t4, x10);
					if any(&t20) {
						let t22: [uint32x4_t; 8];
						let t23 = bits(&t20);
						if t23.count_ones() <= 2 {
							let mut t24 = [0u32; 32];
							let mut t25 = t23;
							while t25 != 0 {
								let j = t25.trailing_zeros() as usize;
								t25 &= t25 - 1;
								let t26: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t28: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t29: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t30 = ib4fb92e1473e244a(l, lid0, splat(u32::MAX), arg0, t26, t27, x3, t28, t29);
								t24[j] = vgetq_lane_u32::<0>(t30[0]);
							}
							t22 = regs8(t24);
						} else {
							let t31: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t33: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t34: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t22 = ib4fb92e1473e244a(l, lid0, t20, arg0, t31, t32, x3, t33, t34);
						}
						t19 = bsl_r(t20, t22, t19);
					}
					{
						t19 = bsl_r(t21, t1, t19);
					}
					ib0c3144fc9ed2ef8(l, lid0, t4, x8, x3, t19);
				}
				let t35 = and_r(t4, live);
				let t36 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_stopped`.
#[inline(always)]
pub(super) unsafe fn i1cf5822ae9a62d6d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (((x0.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	if !t0 {
		t0 = (((x0.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	}
	res = t0;
	return res;
}

/// `merge_sort_items_n`.
#[inline(never)]
pub(super) unsafe fn i1d56286c7b7ddc97(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = ia36614d9a366b542(l, lid0, live, (t0.as_ptr() as *const u8), 0u32, (t7.as_ptr() as *const u8), 0u32, x5);
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i1e3995083095dd67(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i6ec9e45baf2c6f17(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i29bf871469ed5a6c(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i1e66e9afe86b634c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x5 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, (1u32).wrapping_add(x2), t0);
	x6 = i782cd39214e5e9d5(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = and_r(x3, t1);
	let t3 = mul_r(t2, x4);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = and_r(t4, x6);
	let t5 = eq64(x7, x6);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	if any(&t7) {
		let t9: [uint32x4_t; 16];
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words16(x0);
			let t12 = words16(x1);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8)) as usize as u64));
				let t17 = splat64((((((t12[32 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8)) as usize as u64));
				let t18 = splat(t13[j]);
				let t19 = i513f896305560747(l, lid0, splat(u32::MAX), t16, t17, (x2).wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t19[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = i513f896305560747(l, lid0, t7, x0, x1, (x2).wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i1e7126c0c8de1a5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = id9880f17ee619070(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = i887486117567ae7f(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `ord_a1`.
#[inline(never)]
pub(super) unsafe fn i1e8991396e1139c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((92u64) as usize) as *const u8, t1, 128);
	let t3 = i9955f07181bb42fb(l, lid0, live, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32)));
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32((x0b).wrapping_add((116u64) as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32((x0b).wrapping_add((104u64) as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `consolidate_digests_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1f229f74fc040d71(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ibf56bb0be00d5918(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_hex`.
#[inline(never)]
pub(super) unsafe fn i1f7d6104ba746771(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: [uint32x4_t; 8] = lo(x1);
	let t2 = add64(x0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(((43i32) as u32));
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t0, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = x1;
		x1 = sub_r(x1, t7);
	}
	let t9 = ceq_r(x1, x2);
	let t10 = and_r(live, t9);
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = bic_r(live, t10);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			// Lanes part: each its own rounds.
			let t13 = clt_r(x1, x2);
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14: [uint32x4_t; 8] = lo(x1);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = sub_r(x4, t16);
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = [Z; 8];
			let t21 = and_r(t12, t19);
			let t22 = bic_r(t12, t19);
			{
				let t23 = sub_r(x4, t16);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = orr_r(x4, t24);
				let t26 = splat(97u32);
				let t27 = sub_r(t25, t26);
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t22, t29);
				let t32 = bic_r(t22, t29);
				{
					let t33 = orr_r(x4, t24);
					let t34 = sub_r(t33, t26);
					let t35 = add_r(t34, t18);
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = and_r(t12, t38);
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = bic_r(live, t39);
			}
			let t41 = and_r(t12, live);
			if any(&t41) {
				let t42 = mul64(x3, splat64(16u64));
				let t43: [uint32x4_t; 8] = lo(x5);
				let t44 = add64(t42, cat_w(t43, [Z; 8]));
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = and_r(t41, t45);
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = bic_r(live, t46);
				}
			}
			let t48 = and_r(t12, live);
			let t49 = splat(1u32);
			let t50 = add_r(x1, t49);
			let t51 = x1;
			x1 = t50;
			t12 = and_r(t12, live);
		}
		if any(&live) {
			let t52: [uint32x4_t; 8] = lo(x3);
			res = bsl_r(live, t52, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ix_of`.
#[inline(never)]
pub(super) unsafe fn i1f937ad230ade49f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60, mut x2_64, mut x2_68, mut x2_72, mut x2_76, mut x2_80, mut x2_84, mut x2_88, mut x2_92, mut x2_96, mut x2_100, mut x2_104, mut x2_108, mut x2_112, mut x2_116, mut x2_120, mut x2_124, mut x2_128, mut x2_132, mut x2_136, mut x2_140, mut x2_144, mut x2_148, mut x2_152, mut x2_156, mut x2_160, mut x2_164, mut x2_168, mut x2_172, mut x2_176, mut x2_180, mut x2_184, mut x2_188, mut x2_192, mut x2_196] = [[Z; 8]; 50];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = i59cad0beffe4ce0c(l, lid0, live, x0b, x0i);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 184);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 184);
	let t4 = ix_on(live, t1);
	x2_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 184);
	let t5 = ix_on(live, t1);
	x2_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 184);
	let t6 = ix_on(live, t1);
	x2_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 184);
	let t7 = ix_on(live, t1);
	x2_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 184);
	let t8 = ix_on(live, t1);
	x2_24 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(24) as *const u8, t8, 184);
	let t9 = ix_on(live, t1);
	x2_28 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(28) as *const u8, t9, 184);
	let t10 = ix_on(live, t1);
	x2_32 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(32) as *const u8, t10, 184);
	let t11 = ix_on(live, t1);
	x2_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t11, 184);
	let t12 = ix_on(live, t1);
	x2_40 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40) as *const u8, t12, 184);
	let t13 = ix_on(live, t1);
	x2_44 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44) as *const u8, t13, 184);
	let t14 = ix_on(live, t1);
	x2_48 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48) as *const u8, t14, 184);
	let t15 = ix_on(live, t1);
	x2_52 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52) as *const u8, t15, 184);
	let t16 = ix_on(live, t1);
	x2_56 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56) as *const u8, t16, 184);
	let t17 = ix_on(live, t1);
	x2_60 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(60) as *const u8, t17, 184);
	let t18 = ix_on(live, t1);
	x2_64 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(64) as *const u8, t18, 184);
	let t19 = ix_on(live, t1);
	x2_68 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(68) as *const u8, t19, 184);
	let t20 = ix_on(live, t1);
	x2_72 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(72) as *const u8, t20, 184);
	let t21 = ix_on(live, t1);
	x2_76 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(76) as *const u8, t21, 184);
	let t22 = ix_on(live, t1);
	x2_80 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(80) as *const u8, t22, 184);
	let t23 = ix_on(live, t1);
	x2_84 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(84) as *const u8, t23, 184);
	let t24 = ix_on(live, t1);
	x2_88 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(88) as *const u8, t24, 184);
	let t25 = ix_on(live, t1);
	x2_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t25, 184);
	let t26 = ix_on(live, t1);
	x2_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t26, 184);
	let t27 = ix_on(live, t1);
	x2_100 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(100) as *const u8, t27, 184);
	let t28 = ix_on(live, t1);
	x2_104 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(104) as *const u8, t28, 184);
	let t29 = ix_on(live, t1);
	x2_108 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(108) as *const u8, t29, 184);
	let t30 = ix_on(live, t1);
	x2_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t30, 184);
	let t31 = ix_on(live, t1);
	x2_116 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(116) as *const u8, t31, 184);
	let t32 = ix_on(live, t1);
	x2_120 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t32, 184);
	let t33 = ix_on(live, t1);
	x2_124 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(124) as *const u8, t33, 184);
	let t34 = ix_on(live, t1);
	x2_128 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(128) as *const u8, t34, 184);
	let t35 = ix_on(live, t1);
	x2_132 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(132) as *const u8, t35, 184);
	let t36 = ix_on(live, t1);
	x2_136 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(136) as *const u8, t36, 184);
	let t37 = ix_on(live, t1);
	x2_140 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(140) as *const u8, t37, 184);
	let t38 = ix_on(live, t1);
	x2_144 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(144) as *const u8, t38, 184);
	let t39 = ix_on(live, t1);
	x2_148 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(148) as *const u8, t39, 184);
	let t40 = ix_on(live, t1);
	x2_152 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(152) as *const u8, t40, 184);
	let t41 = ix_on(live, t1);
	x2_156 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(156) as *const u8, t41, 184);
	let t42 = ix_on(live, t1);
	x2_160 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(160) as *const u8, t42, 184);
	let t43 = ix_on(live, t1);
	x2_164 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(164) as *const u8, t43, 184);
	let t44 = ix_on(live, t1);
	x2_168 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(168) as *const u8, t44, 184);
	let t45 = ix_on(live, t1);
	x2_172 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(172) as *const u8, t45, 184);
	let t46 = ix_on(live, t1);
	x2_176 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(176) as *const u8, t46, 184);
	let t47 = ix_on(live, t1);
	x2_180 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(180) as *const u8, t47, 184);
	x2_184 = i21aa605487e56a14(l, lid0, live, x1);
	x2_188 = iee18d63e4ba89977(l, lid0, live, x1, x2_184);
	let t48 = splat(8u32);
	let t49 = add_r(x2_184, t48);
	let t50: [uint32x4_t; 8] = lo(t49);
	let t51 = add64(x1, cat_w(t50, [Z; 8]));
	x2_192 = lda_u32(t51, live);
	x2_196 = splat(1u32);
	let mut t52 = live;
	loop {
		// Lanes part: each its own rounds.
		let t53 = clt_r(x2_196, x2_188);
		t52 = and_r(t52, t53);
		if !(any(&t52)) { break; }
		let t54 = splat(2u32);
		let t55 = mul_r(x2_196, t54);
		x2_196 = bsl_r(t52, t55, x2_196);
	}
	let mut t56 = [[0u8; 200]; 32];
	let t57 = words8(x2_0);
	let t58 = words8(x2_4);
	let t59 = words8(x2_8);
	let t60 = words8(x2_12);
	let t61 = words8(x2_16);
	let t62 = words8(x2_20);
	let t63 = words8(x2_24);
	let t64 = words8(x2_28);
	let t65 = words8(x2_32);
	let t66 = words8(x2_36);
	let t67 = words8(x2_40);
	let t68 = words8(x2_44);
	let t69 = words8(x2_48);
	let t70 = words8(x2_52);
	let t71 = words8(x2_56);
	let t72 = words8(x2_60);
	let t73 = words8(x2_64);
	let t74 = words8(x2_68);
	let t75 = words8(x2_72);
	let t76 = words8(x2_76);
	let t77 = words8(x2_80);
	let t78 = words8(x2_84);
	let t79 = words8(x2_88);
	let t80 = words8(x2_92);
	let t81 = words8(x2_96);
	let t82 = words8(x2_100);
	let t83 = words8(x2_104);
	let t84 = words8(x2_108);
	let t85 = words8(x2_112);
	let t86 = words8(x2_116);
	let t87 = words8(x2_120);
	let t88 = words8(x2_124);
	let t89 = words8(x2_128);
	let t90 = words8(x2_132);
	let t91 = words8(x2_136);
	let t92 = words8(x2_140);
	let t93 = words8(x2_144);
	let t94 = words8(x2_148);
	let t95 = words8(x2_152);
	let t96 = words8(x2_156);
	let t97 = words8(x2_160);
	let t98 = words8(x2_164);
	let t99 = words8(x2_168);
	let t100 = words8(x2_172);
	let t101 = words8(x2_176);
	let t102 = words8(x2_180);
	let t103 = words8(x2_184);
	let t104 = words8(x2_188);
	let t105 = words8(x2_192);
	let t106 = words8(x2_196);
	for j in 0..32 { (t56[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t57[j]); (t56[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t58[j]); (t56[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t59[j]); (t56[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t60[j]); (t56[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t61[j]); (t56[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t62[j]); (t56[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t63[j]); (t56[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t64[j]); (t56[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t65[j]); (t56[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t66[j]); (t56[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t67[j]); (t56[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t68[j]); (t56[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t69[j]); (t56[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t70[j]); (t56[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t71[j]); (t56[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t72[j]); (t56[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t73[j]); (t56[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t74[j]); (t56[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t75[j]); (t56[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t76[j]); (t56[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t77[j]); (t56[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t78[j]); (t56[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t79[j]); (t56[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t80[j]); (t56[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t81[j]); (t56[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t82[j]); (t56[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t83[j]); (t56[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t84[j]); (t56[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t85[j]); (t56[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t86[j]); (t56[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t87[j]); (t56[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t88[j]); (t56[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t89[j]); (t56[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t90[j]); (t56[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t91[j]); (t56[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t92[j]); (t56[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t93[j]); (t56[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t94[j]); (t56[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t95[j]); (t56[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t96[j]); (t56[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t97[j]); (t56[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t98[j]); (t56[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t99[j]); (t56[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t100[j]); (t56[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t101[j]); (t56[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t102[j]); (t56[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(t103[j]); (t56[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(t104[j]); (t56[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(t105[j]); (t56[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(t106[j]); }
	for j in 0..32 { { res[j] = (((t56.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `sk_page_remove`.
#[inline(never)]
pub(super) unsafe fn i1f9d178f2a174124(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = iaaaebcf6db95ecd5(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		return;
	}
	let t3 = add64(x0, splat64(2384u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), [Z; 8]);
	let t9 = lt64(x2, x4);
	let mut t10 = [Z; 16];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = eq64(x2, splat64(0u64));
	let t14 = and_r(t13, live);
	if any(&t14) {
		return;
	}
	let t15 = add64(x0, splat64(40u64));
	let t16 = lda_u64(t15, live);
	let t17 = mul64(splat64(2u64), x4);
	let t18 = mul64(t17, x2);
	let t19 = mul64(x2, x2);
	let t20 = sub64(t18, t19);
	let t21 = sub64(t16, t20);
	sta_u64(t15, live, t21);
	let t22 = add64(x0, splat64(2384u64));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t25 = cat_w(t23, t24);
	let t26 = add64(t22, t25);
	let t27 = lda_u32(t26, live);
	let t28: [uint32x4_t; 8] = lo(x2);
	let t29 = sub_r(t27, t28);
	sta_u32(t26, live, t29);
	let t30 = add64(x0, splat64(2384u64));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t33 = cat_w(t31, t32);
	let t34 = add64(t30, t33);
	let t35 = lda_u32(t34, live);
	let t36 = [Z; 8];
	let t37 = ceq_r(t35, t36);
	let t38 = and_r(t37, live);
	if any(&t38) {
		let t39 = add64(x0, splat64(32u64));
		let t40 = lda_u64(t39, live);
		let t41 = t40;
		let t42 = sub64(t40, splat64(1u64));
		sta_u64(t39, live, t42);
	}
}

/// `clif_rows_len`.
#[inline(never)]
pub(super) unsafe fn i1fcb4fc3c4652dbc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = add64(x0, splat64(x2));
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i2071c6c855083c3a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = id981690da1e34cff(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline(always)]
pub(super) unsafe fn i208a905d179fe71c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_pscan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i208c29d923d9bf76(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i7050a0de9ce7f28b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `atoms_end`.
#[inline(never)]
pub(super) unsafe fn i20bffeb4f84fc5fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i0f08257cb9130a5f(l, lid0, live, x0, 64u32, 8u32);
	let t1 = mul64(splat64(8u64), x1);
	let t2 = add64(splat64(t0), t1);
	let t3 = cat_w(live, live);
	let t4 = and_r(t2, t3);
	let t5 = add64(splat64(((a0) as usize as u64)), t4);
	res = lda_u64(t5, live);
	return res;
}

/// `rows_rel`.
#[inline(always)]
pub(super) unsafe fn i21aa605487e56a14(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

