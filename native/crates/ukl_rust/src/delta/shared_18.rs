//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn if895a9bd842349f9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t20 = and_r(live, t19);
	if any(&t20) {
		x34 = x8;
		x10 = bsl_w(t20, x34, x10);
	}
	let t21 = bic_r(live, t19);
	if any(&t21) {
		let t22 = add64(x3, splat64(48u64));
		let t23 = add64(x0, t22);
		x35 = lda_u32(t23, t21);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		let t24 = add64(x38, x39);
		x11 = bsl_w(t21, t24, x11);
		let t25 = splat(1u32);
		let t26 = ceq_r(x6, t25);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t26[r]));
		let t27 = cne_r(x40, t12);
		let t28 = and_r(t21, t27);
		if any(&t28) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, ((6u64) as u32));
			let t29 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t29), [Z; 8]);
			x44 = shl64(x42, ((3u64) as u32));
			x45 = add64(x11, x44);
			let t30 = add64(x0, x45);
			x46 = lda_u64(t30, t28);
			let t31 = add64(x45, splat64(8u64));
			let t32 = add64(x0, t31);
			x47 = lda_u64(t32, t28);
			let t33: [uint32x4_t; 8] = lo(x43);
			let t34 = and_r(t33, t8);
			let t35: [uint32x4_t; 8] = lo(t34);
			x48 = shrv64(x46, t35);
			x49 = shl64(x47, ((1u64) as u32));
			x50 = sub64(splat64(63u64), x43);
			let t36: [uint32x4_t; 8] = lo(x50);
			let t37 = and_r(t36, t8);
			let t38: [uint32x4_t; 8] = lo(t37);
			x51 = shlv64(x49, t38);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = bsl_w(t28, x55, x12);
		}
		let t39 = bic_r(t21, t27);
		if any(&t39) {
			let t40 = splat(3u32);
			let t41 = ceq_r(x6, t40);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r]));
			let t42 = cne_r(x56, t12);
			let t43 = and_r(t39, t42);
			if any(&t43) {
				let t44 = add64(x3, splat64(32u64));
				let t45 = add64(x0, t44);
				x57 = lda_u64(t45, t43);
				let t46 = add64(x3, splat64(40u64));
				let t47 = add64(x0, t46);
				let t48 = lda_u64(t47, t43);
				x14 = bsl_w(t43, t48, x14);
				x58 = sar64(x57, ((16i64) as u32));
				let t49 = splat(65535u32);
				let t50 = and_r(lo(x57), t49);
				x59 = cat_w(lo(t50), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, ((16u64) as u32));
				let t51 = add64(x60, x62);
				x15 = bsl_w(t43, t51, x15);
				let t52 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t52[r]));
				let t53 = mul64(x5, x7);
				x16 = bsl_w(t43, t53, x16);
				let t54 = cne_r(x63, t12);
				let t55 = and_r(t43, t54);
				{
					x64 = 0u64;
					x65 = x64;
					let t56 = splat64(x65);
					x17 = bsl_w(t55, t56, x17);
				}
				let t57 = bic_r(t43, t54);
				{
					x66 = shr64(x16, ((6u64) as u32));
					let t58 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t58), [Z; 8]);
					x68 = shl64(x66, ((3u64) as u32));
					x69 = add64(x11, x68);
					let t59 = add64(x0, x69);
					x70 = lda_u64(t59, t57);
					let t60 = add64(x69, splat64(8u64));
					let t61 = add64(x0, t60);
					x71 = lda_u64(t61, t57);
					let t62: [uint32x4_t; 8] = lo(x67);
					let t63 = and_r(t62, t8);
					let t64: [uint32x4_t; 8] = lo(t63);
					x72 = shrv64(x70, t64);
					x73 = shl64(x71, ((1u64) as u32));
					x74 = sub64(splat64(63u64), x67);
					let t65: [uint32x4_t; 8] = lo(x74);
					let t66 = and_r(t65, t8);
					let t67: [uint32x4_t; 8] = lo(t66);
					x75 = shlv64(x73, t67);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = bsl_w(t57, x78, x17);
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = bsl_w(t43, x82, x13);
			}
			let t68 = bic_r(t39, t42);
			if any(&t68) {
				let t69 = splat(2u32);
				let t70 = ceq_r(x6, t69);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t70[r]));
				let t71 = cne_r(x83, t12);
				let t72 = and_r(t68, t71);
				if any(&t72) {
					let t73 = add64(x3, splat64(12u64));
					let t74 = add64(x0, t73);
					x84 = lda_u32(t74, t72);
					let t75 = cat_w(lo(x84), [Z; 8]);
					x19 = bsl_w(t72, t75, x19);
					x85 = 1u64;
					let t76: [uint32x4_t; 8] = lo(x19);
					let t77 = and_r(t76, t8);
					let t78: [uint32x4_t; 8] = lo(t77);
					x86 = shlv64(splat64(x85), t78);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t79 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t79[r]));
					x89 = 18446744073709551615u64;
					let t80 = cne_r(x88, t12);
					let mut t81 = [Z; 16];
					let t82 = and_r(t72, t80);
					let t83 = bic_r(t72, t80);
					{
						let t84 = splat64(x89);
						t81 = bsl_w(t82, t84, t81);
					}
					{
						t81 = bsl_w(t83, x87, t81);
					}
					x20 = bsl_w(t72, t81, x20);
					let t85 = add64(x3, splat64(16u64));
					let t86 = add64(x0, t85);
					x90 = lda_u32(t86, t72);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t87 = add64(x3, splat64(56u64));
					let t88 = add64(x0, t87);
					x92 = lda_u32(t88, t72);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					let t89 = add64(x95, x96);
					x21 = bsl_w(t72, t89, x21);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					let t90 = splat64(x98);
					x22 = bsl_w(t72, t90, x22);
					x23 = bsl_w(t72, x99, x23);
					let mut t91 = t72;
					let mut t92 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t93 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t91 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t91[r], t92[r]), t93[r]));
						if !(any(&t91)) { break; }
						let mut t94 = [Z; 8];
						let t95 = sub64(x23, x22);
						x25 = bsl_w(t91, t95, x25);
						let t96 = lt64(splat64(1u64), x25);
						x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t96[r]));
						let t97 = cne_r(x100, t12);
						let t98 = and_r(t91, t97);
						if any(&t98) {
							x101 = shr64(x25, ((1u64) as u32));
							x102 = add64(x22, x101);
							x103 = mul64(x102, x19);
							x104 = shr64(x103, ((6u64) as u32));
							let t99 = and_r(lo(x103), t8);
							x105 = cat_w(lo(t99), [Z; 8]);
							x106 = shl64(x104, ((3u64) as u32));
							x107 = add64(x21, x106);
							let t100 = add64(x0, x107);
							x108 = lda_u64(t100, t98);
							let t101 = add64(x107, splat64(8u64));
							let t102 = add64(x0, t101);
							x109 = lda_u64(t102, t98);
							let t103: [uint32x4_t; 8] = lo(x105);
							let t104 = and_r(t103, t8);
							let t105: [uint32x4_t; 8] = lo(t104);
							x110 = shrv64(x108, t105);
							x111 = shl64(x109, ((1u64) as u32));
							x112 = sub64(splat64(63u64), x105);
							let t106: [uint32x4_t; 8] = lo(x112);
							let t107 = and_r(t106, t8);
							let t108: [uint32x4_t; 8] = lo(t107);
							x113 = shlv64(x111, t108);
							x114 = orr_r(x110, x113);
							x115 = and_r(x114, x20);
							let t109 = ge64(x5, x115);
							x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t109[r]));
							let t110 = cne_r(x116, t12);
							let mut t111 = [Z; 16];
							let t112 = and_r(t98, t110);
							let t113 = bic_r(t98, t110);
							{
								t111 = bsl_w(t112, x102, t111);
							}
							{
								t111 = bsl_w(t113, x22, t111);
							}
							x117 = t111;
							let t114 = cne_r(x116, t12);
							let mut t115 = [Z; 16];
							let t116 = and_r(t98, t114);
							let t117 = bic_r(t98, t114);
							{
								t115 = bsl_w(t116, x23, t115);
							}
							{
								t115 = bsl_w(t117, x102, t115);
							}
							x118 = t115;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t98, x119, x22);
							x23 = bsl_w(t98, x120, x23);
							t94 = orr_r(t94, t98);
						}
						let t118 = bic_r(t91, t97);
						if any(&t118) {
							x121 = x22;
							x24 = bsl_w(t118, x121, x24);
							t92 = orr_r(t92, t118);
						}
					}
					let t119 = and_r(t72, live);
					if any(&t119) {
						x122 = mul64(x24, x7);
						x123 = shr64(x122, ((6u64) as u32));
						let t120 = and_r(lo(x122), t8);
						x124 = cat_w(lo(t120), [Z; 8]);
						x125 = shl64(x123, ((3u64) as u32));
						x126 = add64(x11, x125);
						let t121 = add64(x0, x126);
						x127 = lda_u64(t121, t119);
						let t122 = add64(x126, splat64(8u64));
						let t123 = add64(x0, t122);
						x128 = lda_u64(t123, t119);
						let t124: [uint32x4_t; 8] = lo(x124);
						let t125 = and_r(t124, t8);
						let t126: [uint32x4_t; 8] = lo(t125);
						x129 = shrv64(x127, t126);
						x130 = shl64(x128, ((1u64) as u32));
						x131 = sub64(splat64(63u64), x124);
						let t127: [uint32x4_t; 8] = lo(x131);
						let t128 = and_r(t127, t8);
						let t129: [uint32x4_t; 8] = lo(t128);
						x132 = shlv64(x130, t129);
						x133 = orr_r(x129, x132);
						x134 = and_r(x133, x9);
						x135 = add64(x8, x134);
						x136 = x135;
						x18 = bsl_w(t119, x136, x18);
					}
				}
				let t130 = bic_r(t68, t71);
				if any(&t130) {
					let t131 = splat(5u32);
					let t132 = ceq_r(x6, t131);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t132[r]));
					let t133 = cne_r(x137, t12);
					let t134 = and_r(t130, t133);
					{
						let t135 = add64(x3, splat64(12u64));
						let t136 = add64(x0, t135);
						x138 = lda_u32(t136, t134);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t137: [uint32x4_t; 8] = lo(x139);
						let t138 = and_r(t137, t8);
						let t139: [uint32x4_t; 8] = lo(t138);
						x141 = shlv64(splat64(x140), t139);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t140 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t140[r]));
						x144 = 18446744073709551615u64;
						let t141 = cne_r(x143, t12);
						let mut t142 = [Z; 16];
						let t143 = and_r(t134, t141);
						let t144 = bic_r(t134, t141);
						{
							let t145 = splat64(x144);
							t142 = bsl_w(t143, t145, t142);
						}
						{
							t142 = bsl_w(t144, x142, t142);
						}
						x145 = t142;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, ((6u64) as u32));
						let t146 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t146), [Z; 8]);
						x149 = shl64(x147, ((3u64) as u32));
						x150 = add64(x11, x149);
						let t147 = add64(x0, x150);
						x151 = lda_u64(t147, t134);
						let t148 = add64(x150, splat64(8u64));
						let t149 = add64(x0, t148);
						x152 = lda_u64(t149, t134);
						let t150: [uint32x4_t; 8] = lo(x148);
						let t151 = and_r(t150, t8);
						let t152: [uint32x4_t; 8] = lo(t151);
						x153 = shrv64(x151, t152);
						x154 = shl64(x152, ((1u64) as u32));
						x155 = sub64(splat64(63u64), x148);
						let t153: [uint32x4_t; 8] = lo(x155);
						let t154 = and_r(t153, t8);
						let t155: [uint32x4_t; 8] = lo(t154);
						x156 = shlv64(x154, t155);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t156 = add64(x3, splat64(56u64));
						let t157 = add64(x0, t156);
						x159 = lda_u32(t157, t134);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, ((6u64) as u32));
						let t158 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t158), [Z; 8]);
						x168 = shl64(x166, ((3u64) as u32));
						x169 = add64(x164, x168);
						let t159 = add64(x0, x169);
						x170 = lda_u64(t159, t134);
						let t160 = add64(x169, splat64(8u64));
						let t161 = add64(x0, t160);
						x171 = lda_u64(t161, t134);
						let t162: [uint32x4_t; 8] = lo(x167);
						let t163 = and_r(t162, t8);
						let t164: [uint32x4_t; 8] = lo(t163);
						x172 = shrv64(x170, t164);
						x173 = shl64(x171, ((1u64) as u32));
						x174 = sub64(splat64(63u64), x167);
						let t165: [uint32x4_t; 8] = lo(x174);
						let t166 = and_r(t165, t8);
						let t167: [uint32x4_t; 8] = lo(t166);
						x175 = shlv64(x173, t167);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = bsl_w(t134, x179, x26);
					}
					let t168 = bic_r(t130, t133);
					{
						let t169 = add64(x3, splat64(12u64));
						let t170 = add64(x0, t169);
						x180 = lda_u32(t170, t168);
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
						let t177 = and_r(t168, t175);
						let t178 = bic_r(t168, t175);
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
						x188 = lda_u32(t181, t168);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t182 = add64(x3, splat64(56u64));
						let t183 = add64(x0, t182);
						x190 = lda_u32(t183, t168);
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
						x207 = lda_u64(t185, t168);
						let t186 = add64(x206, splat64(8u64));
						let t187 = add64(x0, t186);
						x208 = lda_u64(t187, t168);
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
						x221 = lda_u64(t195, t168);
						let t196 = add64(x220, splat64(8u64));
						let t197 = add64(x0, t196);
						x222 = lda_u64(t197, t168);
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
						let t213 = and_r(t168, t211);
						let t214 = bic_r(t168, t211);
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
						x244 = lda_u64(t217, t168);
						let t218 = add64(x243, splat64(8u64));
						let t219 = add64(x0, t218);
						x245 = lda_u64(t219, t168);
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
						x26 = bsl_w(t168, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t130, x255, x18);
				}
				let t226 = and_r(t68, live);
				if any(&t226) {
					x256 = x18;
					x13 = bsl_w(t226, x256, x13);
				}
			}
			let t227 = and_r(t39, live);
			if any(&t227) {
				x257 = x13;
				x12 = bsl_w(t227, x257, x12);
			}
		}
		let t228 = and_r(t21, live);
		if any(&t228) {
			x258 = x12;
			x10 = bsl_w(t228, x258, x10);
		}
	}
	if any(&live) {
		res = bsl_w(live, x10, res);
		live = bic_r(live, live);
	}
	res
}

/// `order_fences_items_inner`.
#[inline(never)]
pub(super) unsafe fn if9063686b0ec23a4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i0d37ddf2caeb1f9b(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i0d37ddf2caeb1f9b(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i0d37ddf2caeb1f9b(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i0d37ddf2caeb1f9b(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_field`.
#[inline(always)]
pub(super) unsafe fn if965f251d04f4e67(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4e95620788e18839(l, lid0, live, x0, x1);
	let t1 = splat(!(2147483648u32));
	let t2 = and_r(t0, t1);
	res = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	return res;
}

/// `merge_open_inner`.
#[inline(never)]
pub(super) unsafe fn if9ed405840d16364(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((0i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	i7243ecff7e6dfd01(l, lid0, (t35.as_ptr() as *const u8), 0u32, x9, x10, arg8);
	let t39 = iota(x9);
	let t40 = cne_r(t39, t0);
	let t41 = mvn_r(t40);
	let mut t42: [uint32x4_t; 8] = t40;
	if any(&t41) {
		let t43 = i1a6450ccb336631b(l, lid0, t41, (t35.as_ptr() as *const u8), 0u32);
		t42 = bsl_r(t41, t43, t42);
	}
	{
		live = bic_r(live, t42);
	}
	if any(&live) {
		let t44 = splat64(((arg0) as usize as u64));
		let t45 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t46 = i335cdf2d5e145d93(l, lid0, live, t44, t45);
		let t47 = ix_on(live, t33);
		let t48 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
		let t49 = ia870210322eed996(l, lid0, live, (t29.as_ptr() as *const u8), 0u32);
		let t50 = ix_on(live, t33);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i700a268a2eaa4296(l, lid0, live, (t35.as_ptr() as *const u8), 0u32);
		let t53 = mul_r(t51, t52);
		let t54 = i543239df0bdaf391(l, lid0, live, t46, t48, t53);
		i892f787e3b40d840(l, lid0, live, (t29.as_ptr() as *const u8), 0u32, (t35.as_ptr() as *const u8), 0u32, x17, (t54.as_ptr() as *const u8), 0u32, 2u32, arg5);
		let t55 = splat64(((arg5) as usize as u64));
		let t56 = i1a84ecdfbff114bd(l, lid0, live, t55);
		let t57 = mvn_r(t56);
		let t58 = and_r(t57, live);
		if any(&t58) {
			let t59 = ieaf7b6b0948fa158(l, lid0, live, (t29.as_ptr() as *const u8), 0u32, x17);
			i4ee7fd571732c05d(l, lid0, live, x17, (t59.as_ptr() as *const u8), 0u32, arg5);
		}
	}
}

/// `clif_f16_columns`.
#[inline(always)]
pub(super) unsafe fn ifa2431210eae9843(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = i93ea146c657b2597(l, lid0, live, x0, x1, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	return res;
}

/// `docs_len`.
#[inline(always)]
pub(super) unsafe fn ifa3c062e7d5a68c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ifa9be41c1587e377(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((3u32) & 31) as i32))));
	x4 = i4631c6e7df163db5(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t10 = ifcd263dbd07d4c81(l, lid0, t8, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = i885df60e8180445f(l, lid0, t8, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!(0u64)), t16);
			x8 = and_r(t17, splat64(!(255u64)));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(t8, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, ((8u64) as u32));
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, ((16u64) as u32));
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, ((32u64) as u32));
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				// Lanes part: each its own rounds.
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !(any(&t39)) { break; }
				let t41 = i1e66e9afe86b634c(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `delta_sort_start`.
#[inline(never)]
pub(super) unsafe fn ifb4a740fdafe1cce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = splat(64u32);
	sta_u32(t1, live, t2);
	let t3 = splat(4u32);
	let t4 = add_r(x1, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x0, cat_w(t5, [Z; 8]));
	let t7 = [Z; 8];
	sta_u32(t6, live, t7);
}

/// `consolidate_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn ifbc08557d984221e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i363862d90d8d9b1e(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i363862d90d8d9b1e(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i363862d90d8d9b1e(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i363862d90d8d9b1e(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn ifc109f637933fd93(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i27c9e286896222f0(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i27c9e286896222f0(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i27c9e286896222f0(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i27c9e286896222f0(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_group_scan`.
#[inline(never)]
pub(super) unsafe fn ifc615e159f0789dc(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [[Z; 8]; 4];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x6 = t0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x7);
		let t2 = clt_r(t1, x2);
		if !(any(&t2)) { break; }
		x8 = x3.wrapping_add(x7);
		let t3 = iota(x8);
		let t4 = clt_r(t3, x2);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		{
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t8 = add_r(x1, t7);
			let t9: [uint32x4_t; 8] = lo(t8);
			let t10 = add64(x0, cat_w(t9, [Z; 8]));
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x9 = t5;
		let t12 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t13 = iota(0u32);
		x10_0 = ld_u32((t12.as_ptr() as *const u8) as *const u8, t13, 8);
		x10_4 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 8);
		let t14 = clt_r(t3, x2);
		{
			let t15 = add_r(x6, x10_0);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t17 = add_r(x1, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			let t19 = add64(x0, cat_w(t18, [Z; 8]));
			sta_u32(t19, t14, t15);
		}
		x6 = add_r(x6, x10_4);
		x7 = (x7).wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `ukl_sg_sum_native`.
#[inline(always)]
pub(super) unsafe fn ifc735fa258c087d0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let mut t2: u32 = 0;
	for j in 0..32 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = (t2 as u32);
	return res;
}

/// `probe_open`.
#[inline(never)]
pub(super) unsafe fn ifc9481e4765aed9b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut x7 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i6521578ba54439a8(l, lid0, live, t1, x1);
	let t3 = add64(x0, splat64(8u64));
	let t4: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	let t5 = words16(t3);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), (((t5[32 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = add64(x0, splat64(84u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((84u64) as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t10, 64);
	let t12 = add64(x0, splat64(88u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((88u64) as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t14, 64);
	let t16 = add64(x0, splat64(104u64));
	let t17: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t18, 64);
	let t20 = add64(x0, splat64(108u64));
	let t21: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = add64(x0, splat64(96u64));
	let t23: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = and_r(live, t29);
	{
		live = bic_r(live, t30);
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(((t2.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t31, 64);
		let t33 = add64(t32, splat64(0u64));
		let t34 = lda_u8(t33, live);
		let t35 = add64(x0, splat64(92u64));
		let t36: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = and_r(live, t38);
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				// Lanes part: each its own rounds.
				let t43 = clt_r(x3, x4);
				t42 = and_r(t42, t43);
				if !(any(&t42)) { break; }
				let t44 = add_r(x3, x4);
				x5 = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1)));
				let t45 = add64(x0, splat64(92u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = ifd15e5b3859e8699(l, lid0, t42, (t2.as_ptr() as *const u8), 0u32, x5, t47);
				let t49 = add64(x0, splat64(72u64));
				let t50: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = and_r(t42, t52);
				{
					let t54 = splat(1u32);
					let t55 = add_r(x5, t54);
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = bic_r(t42, t52);
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = add64(x0, splat64(96u64));
			let t58: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
			let t59 = [Z; 8];
			sta_u32(t57, t39, t59);
			let t60 = add64(x0, splat64(104u64));
			let t61: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
			sta_u32(t60, t39, x3);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t62 = add64(x0, splat64(92u64));
			let t63: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = ib7bbebdcc82f8fe6(l, lid0, live, (t2.as_ptr() as *const u8), 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = and_r(live, t66);
			{
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = add64(x0, splat64(72u64));
				let t73: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i3a185f5d84a3618b(l, lid0, live, t71, 0u64, t75, t74);
				x7 = ic15f29c3462690ea(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = add64(x0, splat64(96u64));
				let t78: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = add64(x0, splat64(100u64));
				let t81: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((100u64) as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, ((32u64) as u32));
				let t83: [uint32x4_t; 8] = lo(t82);
				let t84 = add64(x0, splat64(104u64));
				let t85: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = add64(x0, splat64(104u64));
				let t87: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: [uint32x4_t; 8] = lo(x7);
				let t90 = add_r(t88, t89);
				let t91 = add64(x0, splat64(108u64));
				let t92: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `clif_f16_column`.
#[inline(never)]
pub(super) unsafe fn ifcd263dbd07d4c81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i93ea146c657b2597(l, lid0, live, x0, x1, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = ifa2431210eae9843(l, lid0, live, x0, x1, 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i93ea146c657b2597(l, lid0, live, x0, x1, 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t5 = sub_r(t3, t4);
	let t6 = splat(1024u32);
	x5 = ic66877c3eb8a5d9c(l, lid0, live, t5, t6);
	let t7 = ifa2431210eae9843(l, lid0, live, x0, x1, x2);
	let t8 = mul_r(x5, t7);
	res = add_r(x4, t8);
	return res;
}

/// `merge_pscan_inner`.
#[inline(never)]
pub(super) unsafe fn ifd04c23b91d15f8a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((0i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	let t39 = splat64(((arg0) as usize as u64));
	let t40 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t41 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t39, t40);
	let t42 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t43 = ia870210322eed996(l, lid0, splat(u32::MAX), (t29.as_ptr() as *const u8), 0u32);
	let t44 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t33, 184);
	let t45 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t35.as_ptr() as *const u8), 0u32);
	let t46 = mul_r(t44, t45);
	let t47 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t41, t42, t46);
	i8a7f71fe75c8d1ad(l, lid0, (t35.as_ptr() as *const u8), 0u32, x17, x9, x10, arg8, arg5);
	i7e6feff1af442c86(l, lid0, (t35.as_ptr() as *const u8), 0u32, (t47.as_ptr() as *const u8), 0u32, x9, x10, arg8_x7);
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn ifd15e5b3859e8699(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	if06e3cdc13152cc3(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i541d022b206bafb5(l, lid0, live, t4, x1, x2);
	return res;
}

/// `merge_ranges_items_inner`.
#[inline(never)]
pub(super) unsafe fn ifdae665dabe24a04(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i1758dbc7acce0078(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i1758dbc7acce0078(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i1758dbc7acce0078(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i1758dbc7acce0078(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_xpasses_again_inner`.
#[inline(never)]
pub(super) unsafe fn ifdb2beeb006aad02(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			't0: {
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t1 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t2 = splat64(((x9) as usize as u64));
					t1 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t2);
				}
				if any(&t1) {
					let t3 = [Z; 8];
					ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
					break 't0;
				}
				let t4: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t5: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t6: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t7: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = id22b456c4f5015bd(l, lid0, splat(u32::MAX), arg0, t4, t5, x3, t6, t7);
				let mut t8 = [Z; 8];
				let t9 = mvn_r(x10);
				{
					let t10 = splat(1u32);
					t8 = bsl_r(x10, t10, t8);
				}
				{
					let t11 = [Z; 8];
					t8 = bsl_r(t9, t11, t8);
				}
				(x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t8[7]));
				if any(&x10) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t12 = [Z; 8];
				let t13 = mvn_r(x10);
				if any(&x10) {
					let t14: [uint32x4_t; 8];
					let t15 = bits(&x10);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 32];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t22 = ibac18389dd6b7c14(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = vgetq_lane_u32::<0>(t22[0]);
						}
						t14 = regs8(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t14 = ibac18389dd6b7c14(l, lid0, x10, arg0, t23, t24, x3, t25, t26);
					}
					t12 = bsl_r(x10, t14, t12);
				}
				{
					let t27 = [Z; 8];
					t12 = bsl_r(t13, t27, t12);
				}
				ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t12);
			}
			let t28 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let mut t29 = live;
		loop {
			// Lanes part: each its own rounds.
			let t30 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
			t29 = and_r(t29, t30);
			if !(any(&t29)) { break; }
			let mut t31 = [Z; 8];
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t32 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
			if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
				let t33 = splat64(((x9) as usize as u64));
				t32 = i1a84ecdfbff114bd(l, lid0, t29, t33);
			}
			let t34 = and_r(t32, t29);
			if any(&t34) {
				let t35 = [Z; 8];
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t35);
				t31 = orr_r(t31, t29);
			}
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t31[r]));
			if any(&t36) {
				let t37: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t38: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t39: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t40: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = id22b456c4f5015bd(l, lid0, t29, arg0, t37, t38, x3, t39, t40);
				let mut t41 = [Z; 8];
				let t42 = and_r(t29, x10);
				let t43 = bic_r(t29, x10);
				{
					let t44 = splat(1u32);
					t41 = bsl_r(t42, t44, t41);
				}
				{
					let t45 = [Z; 8];
					t41 = bsl_r(t43, t45, t41);
				}
				let t46 = bits(&t29);
				if t46 != 0 {
				    let j = 31 - t46.leading_zeros() as usize;
				    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t41)[j]);
				}
				let t47 = and_r(x10, t29);
				if any(&t47) {
					if any(&t29) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
				}
				let mut t48 = [Z; 8];
				let t49 = and_r(t29, x10);
				let t50 = bic_r(t29, x10);
				if any(&t49) {
					let t51: [uint32x4_t; 8];
					let t52 = bits(&t49);
					if t52.count_ones() <= 2 {
						let mut t53 = [0u32; 32];
						let mut t54 = t52;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t56: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t57: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t58: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t59 = ibac18389dd6b7c14(l, lid0, splat(u32::MAX), arg0, t55, t56, x3, t57, t58);
							t53[j] = vgetq_lane_u32::<0>(t59[0]);
						}
						t51 = regs8(t53);
					} else {
						let t60: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t61: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t62: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t63: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t51 = ibac18389dd6b7c14(l, lid0, t49, arg0, t60, t61, x3, t62, t63);
					}
					t48 = bsl_r(t49, t51, t48);
				}
				{
					let t64 = [Z; 8];
					t48 = bsl_r(t50, t64, t48);
				}
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t48);
			}
			let t65 = and_r(t29, live);
			let t66 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t67 = iota(gid0);
		let t68 = [Z; 8];
		let t69 = cne_r(t67, t68);
		let t70 = and_r(live, t69);
		{
			live = bic_r(live, t70);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t71 = live;
			loop {
				// Lanes part: each its own rounds.
				let t72 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t71 = and_r(t71, t72);
				if !(any(&t71)) { break; }
				let mut t73 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t74 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t75 = splat64(((x9) as usize as u64));
					t74 = i1a84ecdfbff114bd(l, lid0, t71, t75);
				}
				let t76 = and_r(t74, t71);
				if any(&t76) {
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t68);
					t73 = orr_r(t73, t71);
				}
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t71[r], live[r]), t73[r]));
				if any(&t77) {
					let t78: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t79: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t80: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t81: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = id22b456c4f5015bd(l, lid0, t71, arg0, t78, t79, x3, t80, t81);
					let mut t82 = [Z; 8];
					let t83 = and_r(t71, x10);
					let t84 = bic_r(t71, x10);
					{
						let t85 = splat(1u32);
						t82 = bsl_r(t83, t85, t82);
					}
					{
						t82 = bsl_r(t84, t68, t82);
					}
					let t86 = bits(&t71);
					if t86 != 0 {
					    let j = 31 - t86.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t82)[j]);
					}
					let t87 = and_r(x10, t71);
					if any(&t87) {
						if any(&t71) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t88 = [Z; 8];
					let t89 = and_r(t71, x10);
					let t90 = bic_r(t71, x10);
					if any(&t89) {
						let t91: [uint32x4_t; 8];
						let t92 = bits(&t89);
						if t92.count_ones() <= 2 {
							let mut t93 = [0u32; 32];
							let mut t94 = t92;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t96: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t97: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t98: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t99 = ibac18389dd6b7c14(l, lid0, splat(u32::MAX), arg0, t95, t96, x3, t97, t98);
								t93[j] = vgetq_lane_u32::<0>(t99[0]);
							}
							t91 = regs8(t93);
						} else {
							let t100: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t101: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t102: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t103: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t91 = ibac18389dd6b7c14(l, lid0, t89, arg0, t100, t101, x3, t102, t103);
						}
						t88 = bsl_r(t89, t91, t88);
					}
					{
						t88 = bsl_r(t90, t68, t88);
					}
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t88);
				}
				let t104 = and_r(t71, live);
				let t105 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_is_statement`.
#[inline(never)]
pub(super) unsafe fn ifdf6f5c18983262b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = cne_r(x1, t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = add64(x0, splat64(8u64));
		let t5 = lda_u64(t4, t2);
		let t6 = add64(x0, splat64(32u64));
		let t7 = i75957736ece9f6bf(l, lid0, t2, t5, t6, x1);
		let t8 = ceq_r(t7, t0);
		t3 = bsl_r(t2, t8, t3);
	}
	let t9 = and_r(live, t3);
	let mut t10: [uint32x4_t; 8] = t3;
	if any(&t9) {
		let t11 = i49649507f09e4211(l, lid0, t9, x0, x1);
		t10 = bsl_r(t9, t11, t10);
	}
	res = t10;
	return res;
}

/// `k0_text`.
#[inline(always)]
pub(super) unsafe fn ifdf99fc770e05264(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i8c32ce7d867d2f19(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), [Z; 8]);
	return res;
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn ife2980b2005b82f9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64(((t8[32 + j] as u64) << 32 | t8[j] as u64));
				let t12 = i20bffeb4f84fc5fd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i8d115fcb7cad6494(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i8d115fcb7cad6494(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i03e3f4a7294fd5e6(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !(any(&t15)) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			// Lanes part: each its own rounds.
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !(any(&t22)) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t41 = add64(x4, splat64(1u64));
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = and_r(t22, live);
		}
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t43 = [Z; 8];
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = and_r(t44, t45);
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_end_few`.
#[inline(never)]
pub(super) unsafe fn ife30d074291cb953(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = and_r(x1, splat64(((!((4096i64).wrapping_sub(1i64))) as u64)));
	let t0 = add64(x0, splat64(16u64));
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = i7f54ce1435ba8d27(l, lid0, live, x1);
	x6 = i7f54ce1435ba8d27(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t2 = splat(x7);
		let t3 = clt_r(t2, x4);
		let t4 = and_r(t3, live);
		if !(any(&t4)) { break; }
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((((x7) as u64)).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
		let t8 = lda_u64(t7, live);
		let t9 = ge64s(t8, x3);
		let t10 = and_r(x5, t9);
		let t11 = add64(x0, splat64(1360u64));
		let t12 = add64(t11, splat64((((x7) as u64)).wrapping_mul(16u64)));
		let t13 = add64(t12, splat64((0u64).wrapping_mul(8u64)));
		let t14 = lda_u64(t13, live);
		let t15 = sub64(t14, x3);
		let t16 = lt64s(t15, splat64(((4096i64) as u64)));
		x5 = and_r(t10, t16);
		let t17 = and_r(live, x6);
		let mut t18: [uint32x4_t; 8] = x6;
		if any(&t17) {
			let t19 = add64(x0, splat64(1360u64));
			let t20 = add64(t19, splat64((((x7) as u64)).wrapping_mul(16u64)));
			let t21 = add64(t20, splat64((0u64).wrapping_mul(8u64)));
			let t22 = lda_u64(t21, t17);
			let t23 = i7f54ce1435ba8d27(l, lid0, t17, t22);
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t24 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let t25 = and_r(x5, live);
	if any(&t25) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (4096u32))) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27 = add64(t26, splat64((((x8) as u64)).wrapping_mul(4u64)));
			let t28 = [Z; 8];
			sta_u32(t27, live, t28);
			let t29 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t30 = add64(x0, splat64(24u64));
		sta_u64(t30, live, x3);
		let t31 = add64(x0, splat64(32u64));
		let t32 = splat64(0u64);
		sta_u64(t31, live, t32);
		let t33 = add64(x0, splat64(40u64));
		sta_u64(t33, live, t32);
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t34 = splat(x9);
			let t35 = clt_r(t34, x4);
			let t36 = and_r(t35, live);
			if !(any(&t36)) { break; }
			let t37 = add64(x0, splat64(32u64));
			let t38 = lda_u64(t37, live);
			let t39 = add64(x0, splat64(1360u64));
			let t40 = add64(t39, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t41 = add64(t40, splat64((1u64).wrapping_mul(8u64)));
			let t42 = lda_u64(t41, live);
			let t43 = lt64s(splat64(((0i64) as u64)), t42);
			let mut t44 = [Z; 8];
			let t45 = and_r(live, t43);
			let t46 = bic_r(live, t43);
			{
				let t47 = splat(1u32);
				t44 = bsl_r(t45, t47, t44);
			}
			{
				let t48 = [Z; 8];
				t44 = bsl_r(t46, t48, t44);
			}
			let t49: [uint32x4_t; 8] = lo(t44);
			let t50 = add64(t38, cat_w(t49, [Z; 8]));
			sta_u64(t37, live, t50);
			let t51 = add64(x0, splat64(1360u64));
			let t52 = add64(t51, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t53 = add64(t52, splat64((1u64).wrapping_mul(8u64)));
			let t54 = lda_u64(t53, live);
			let t55: [uint32x4_t; 8] = lo(t54);
			let t56 = add64(x0, splat64(2384u64));
			let t57 = add64(x0, splat64(1360u64));
			let t58 = add64(t57, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t59 = add64(t58, splat64((0u64).wrapping_mul(8u64)));
			let t60 = lda_u64(t59, live);
			let t61 = sub64(t60, x3);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t62[r]));
			let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t62[r]));
			let t65 = cat_w(t63, t64);
			let t66 = add64(t56, t65);
			sta_u32(t66, live, t55);
			let t67 = add64(x0, splat64(40u64));
			let t68 = lda_u64(t67, live);
			let t69 = add64(x0, splat64(1360u64));
			let t70 = add64(t69, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t71 = add64(t70, splat64((1u64).wrapping_mul(8u64)));
			let t72 = lda_u64(t71, live);
			let t73 = add64(x0, splat64(1360u64));
			let t74 = add64(t73, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t75 = add64(t74, splat64((1u64).wrapping_mul(8u64)));
			let t76 = lda_u64(t75, live);
			let t77 = mul64(t72, t76);
			let t78 = add64(t68, t77);
			sta_u64(t67, live, t78);
			let t79 = x9;
			x9 = (x9).wrapping_add(1u32);
		}
		let t80 = i5f12cfc23a61b623(l, lid0, live, x0, x1, x2);
		let t81 = add64(x0, splat64(8u64));
		let t82 = splat64(1u64);
		sta_u64(t81, live, t82);
		let t83 = add64(x0, splat64(16u64));
		let t84 = splat64(18446744073709551615u64);
		sta_u64(t83, live, t84);
	} else {
		let t85 = and_r(x6, live);
		if any(&t85) {
			ibf92febd3aae6df2(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t86 = splat(x10);
				let t87 = clt_r(t86, x4);
				let t88 = and_r(t87, live);
				if !(any(&t88)) { break; }
				let t89 = add64(x0, splat64(1360u64));
				let t90 = add64(t89, splat64((((x10) as u64)).wrapping_mul(16u64)));
				let t91 = add64(t90, splat64((0u64).wrapping_mul(8u64)));
				let t92 = lda_u64(t91, live);
				let t93 = add64(x0, splat64(1360u64));
				let t94 = add64(t93, splat64((((x10) as u64)).wrapping_mul(16u64)));
				let t95 = add64(t94, splat64((1u64).wrapping_mul(8u64)));
				let t96 = lda_u64(t95, live);
				i7eaaba2fde60dbe7(l, lid0, live, x0, t92, t96);
				let t97 = x10;
				x10 = (x10).wrapping_add(1u32);
			}
			let t98 = ie0a46ac87e9a4b7b(l, lid0, live, x0, x1, x2);
		} else {
			i98021750544c2fd9(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t99 = splat(x11);
				let t100 = clt_r(t99, x4);
				let t101 = and_r(t100, live);
				if !(any(&t101)) { break; }
				let t102 = add64(x0, splat64(1360u64));
				let t103 = add64(t102, splat64((((x11) as u64)).wrapping_mul(16u64)));
				let t104 = add64(t103, splat64((0u64).wrapping_mul(8u64)));
				let t105 = lda_u64(t104, live);
				let t106 = add64(x0, splat64(1360u64));
				let t107 = add64(t106, splat64((((x11) as u64)).wrapping_mul(16u64)));
				let t108 = add64(t107, splat64((1u64).wrapping_mul(8u64)));
				let t109 = lda_u64(t108, live);
				i8c54232eb05d9dc9(l, lid0, live, x0, t105, t109);
				let t110 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t111 = splat64(x2);
			i8c54232eb05d9dc9(l, lid0, live, x0, x1, t111);
			iddb294e798da60a6(l, lid0, live, x0);
		}
	}
}

/// `merge_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn ife74cbb00ea23e48(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((0i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t56: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t57 = ldj_u32(|j| (t56[j] as *const u8) as *const u8);
			let t58 = splat64(((arg0) as usize as u64));
			let t59 = if7427150a26a82ee(l, lid0, live, t58, t57);
			let t60 = ix_on(live, t46);
			let t61 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t60, 40);
			let t62 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t63 = ix_on(live, t46);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t66 = mul_r(t64, t65);
			let t67 = i543239df0bdaf391(l, lid0, live, t59, t61, t66);
			let t68 = i9225d9aea2f3d601(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t69 = splat(8u32);
			let t70 = add_r(t68, t69);
			let t71 = clt_r(x9, t70);
			let t72 = and_r(live, t71);
			if any(&t72) {
				let t73 = i9225d9aea2f3d601(l, lid0, t72, (t40.as_ptr() as *const u8), 0u32);
				let t74 = i5b6da504ba9f24fe(l, lid0, t72, x12, t73);
				i64e426ca231596f2(l, lid0, t72, x12, (t67.as_ptr() as *const u8), 0u32, (t74.as_ptr() as *const u8), 0u32, x9);
			}
			let t75 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t76 = ix_on(live, t46);
			let t77 = ld_u32((t75.as_ptr() as *const u8) as *const u8, t76, 184);
			let t78 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t79 = mul_r(t77, t78);
			let t80 = clt_r(x9, t79);
			let t81 = and_r(live, t80);
			if any(&t81) {
				let t82 = i1f937ad230ade49f(l, lid0, t81, (t40.as_ptr() as *const u8), 0u32, x12);
				let t83 = ix_on(t81, t46);
				let t84 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t83, 64);
				let t85 = ix_on(t81, t46);
				let t86 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t85, 40);
				let t87 = ix_on(t81, t46);
				let t88 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t87, 40);
				let t89 = i2f55bcabb67d7702(l, lid0, t81, t84, t30, t86, t88);
				iad402907212d58b8(l, lid0, t81, x12, (t67.as_ptr() as *const u8), 0u32, (t82.as_ptr() as *const u8), 0u32, t89, x9);
			}
		}
	}
}

/// `src_less`.
#[inline(never)]
pub(super) unsafe fn iff18169324cde1be(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = ie0e0b3fcceee0517(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(((0i32) as u32));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r])));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = and_r(t2, t3);
	res = orr_r(t1, t4);
	return res;
}

