//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `blk`.
pub(super) unsafe fn i624faaa851c88861(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize).wrapping_add(160usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize).wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(8usize).wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a7: *const u8 = (x0.wrapping_add(8usize).wrapping_add(40usize) as *const *const u8).read_unaligned();
    let a8: *const u8 = (x0.wrapping_add(8usize).wrapping_add(48usize) as *const *const u8).read_unaligned();
    let a9: *const u8 = (x0.wrapping_add(8usize).wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a10: *const u8 = (x0.wrapping_add(8usize).wrapping_add(64usize) as *const *const u8).read_unaligned();
    let a11: *const u8 = (x0.wrapping_add(8usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a12: *const u8 = (x0.wrapping_add(8usize).wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a13: *const u8 = (x0.wrapping_add(8usize).wrapping_add(88usize) as *const *const u8).read_unaligned();
    let a14: *const u8 = (x0.wrapping_add(8usize).wrapping_add(96usize) as *const *const u8).read_unaligned();
    let a15: *const u8 = (x0.wrapping_add(8usize).wrapping_add(104usize) as *const *const u8).read_unaligned();
    let a16: *const u8 = (x0.wrapping_add(8usize).wrapping_add(112usize) as *const *const u8).read_unaligned();
    let a17: *const u8 = (x0.wrapping_add(8usize).wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a18: *const u8 = (x0.wrapping_add(8usize).wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a19: *const u8 = (x0.wrapping_add(8usize).wrapping_add(136usize) as *const *const u8).read_unaligned();
    let a20: *const u8 = (x0.wrapping_add(8usize).wrapping_add(144usize) as *const *const u8).read_unaligned();
    let a21: *const u8 = (x0.wrapping_add(8usize).wrapping_add(152usize) as *const *const u8).read_unaligned();
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i851c09288cf0ff52(l, lid0, live, t0, x1);
	let t2 = t1 + splat64(16u64);
	x2 = lda_u64(t2, live);
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<2> = lo(t3);
	let t5 = splat((a1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = ceq_r(t5, t4);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		let t10 = splat64(((a2 as usize).wrapping_sub((((a1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
		t7 = bsl_w(t8, t10, t7);
	}
	{
		let t11: *const u8;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t11 = 0u64 as u64 as usize as *const u8;
		} else {
			let t12 = shr64(x2, 32u64 as u32);
			let t13: R<2> = lo(t12);
			let t14 = splat((a1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = ceq_r(t14, t13);
			let mut t16 = Z4;
			let t17 = t9 & t15;
			let t18 = t9 & !t15;
			{
				let t19 = splat64(((a3 as usize).wrapping_sub((((a1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
				t16 = bsl_w(t17, t19, t16);
			}
			{
				let t20: *const u8;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t20 = 0u64 as u64 as usize as *const u8;
				} else {
					let t21 = shr64(x2, 32u64 as u32);
					let t22: R<2> = lo(t21);
					let t23 = splat((a1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t24 = ceq_r(t23, t22);
					let mut t25 = Z4;
					let t26 = t18 & t24;
					let t27 = t18 & !t24;
					{
						let t28 = splat64(((a4 as usize).wrapping_sub((((a1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
						t25 = bsl_w(t26, t28, t25);
					}
					{
						let t29: *const u8;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t29 = 0u64 as u64 as usize as *const u8;
						} else {
							let t30 = shr64(x2, 32u64 as u32);
							let t31: R<2> = lo(t30);
							let t32 = splat((a1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t33 = ceq_r(t32, t31);
							let mut t34 = Z4;
							let t35 = t27 & t33;
							let t36 = t27 & !t33;
							{
								let t37 = splat64(((a5 as usize).wrapping_sub((((a1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
								t34 = bsl_w(t35, t37, t34);
							}
							{
								let t38: *const u8;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t38 = 0u64 as u64 as usize as *const u8;
								} else {
									let t39 = shr64(x2, 32u64 as u32);
									let t40: R<2> = lo(t39);
									let t41 = splat((a1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t42 = ceq_r(t41, t40);
									let mut t43 = Z4;
									let t44 = t36 & t42;
									let t45 = t36 & !t42;
									{
										let t46 = splat64(((a6 as usize).wrapping_sub((((a1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
										t43 = bsl_w(t44, t46, t43);
									}
									{
										let t47: *const u8;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t47 = 0u64 as u64 as usize as *const u8;
										} else {
											let t48 = shr64(x2, 32u64 as u32);
											let t49: R<2> = lo(t48);
											let t50 = splat((a1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t51 = ceq_r(t50, t49);
											let mut t52 = Z4;
											let t53 = t45 & t51;
											let t54 = t45 & !t51;
											{
												let t55 = splat64(((a7 as usize).wrapping_sub((((a1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
												t52 = bsl_w(t53, t55, t52);
											}
											{
												let t56: *const u8;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t56 = 0u64 as u64 as usize as *const u8;
												} else {
													let t57 = shr64(x2, 32u64 as u32);
													let t58: R<2> = lo(t57);
													let t59 = splat((a1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
													let t60 = ceq_r(t59, t58);
													let mut t61 = Z4;
													let t62 = t54 & t60;
													let t63 = t54 & !t60;
													{
														let t64 = splat64(((a8 as usize).wrapping_sub((((a1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
														t61 = bsl_w(t62, t64, t61);
													}
													{
														let t65: *const u8;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t65 = 0u64 as u64 as usize as *const u8;
														} else {
															let t66 = shr64(x2, 32u64 as u32);
															let t67: R<2> = lo(t66);
															let t68 = splat((a1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
															let t69 = ceq_r(t68, t67);
															let mut t70 = Z4;
															let t71 = t63 & t69;
															let t72 = t63 & !t69;
															{
																let t73 = splat64(((a9 as usize).wrapping_sub((((a1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																t70 = bsl_w(t71, t73, t70);
															}
															{
																let t74: *const u8;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t74 = 0u64 as u64 as usize as *const u8;
																} else {
																	let t75 = shr64(x2, 32u64 as u32);
																	let t76: R<2> = lo(t75);
																	let t77 = splat((a1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																	let t78 = ceq_r(t77, t76);
																	let mut t79 = Z4;
																	let t80 = t72 & t78;
																	let t81 = t72 & !t78;
																	{
																		let t82 = splat64(((a10 as usize).wrapping_sub((((a1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																		t79 = bsl_w(t80, t82, t79);
																	}
																	{
																		let t83: *const u8;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t83 = 0u64 as u64 as usize as *const u8;
																		} else {
																			let t84 = shr64(x2, 32u64 as u32);
																			let t85: R<2> = lo(t84);
																			let t86 = splat((a1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																			let t87 = ceq_r(t86, t85);
																			let mut t88 = Z4;
																			let t89 = t81 & t87;
																			let t90 = t81 & !t87;
																			{
																				let t91 = splat64(((a11 as usize).wrapping_sub((((a1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																				t88 = bsl_w(t89, t91, t88);
																			}
																			{
																				let t92: *const u8;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t92 = 0u64 as u64 as usize as *const u8;
																				} else {
																					let t93 = shr64(x2, 32u64 as u32);
																					let t94: R<2> = lo(t93);
																					let t95 = splat((a1.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																					let t96 = ceq_r(t95, t94);
																					let mut t97 = Z4;
																					let t98 = t90 & t96;
																					let t99 = t90 & !t96;
																					{
																						let t100 = splat64(((a12 as usize).wrapping_sub((((a1.wrapping_add(21u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																						t97 = bsl_w(t98, t100, t97);
																					}
																					{
																						let t101: *const u8;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t101 = 0u64 as u64 as usize as *const u8;
																						} else {
																							let t102 = shr64(x2, 32u64 as u32);
																							let t103: R<2> = lo(t102);
																							let t104 = splat((a1.wrapping_add(22u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																							let t105 = ceq_r(t104, t103);
																							let mut t106 = Z4;
																							let t107 = t99 & t105;
																							let t108 = t99 & !t105;
																							{
																								let t109 = splat64(((a13 as usize).wrapping_sub((((a1.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																								t106 = bsl_w(t107, t109, t106);
																							}
																							{
																								let t110: *const u8;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t110 = 0u64 as u64 as usize as *const u8;
																								} else {
																									let t111 = shr64(x2, 32u64 as u32);
																									let t112: R<2> = lo(t111);
																									let t113 = splat((a1.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																									let t114 = ceq_r(t113, t112);
																									let mut t115 = Z4;
																									let t116 = t108 & t114;
																									let t117 = t108 & !t114;
																									{
																										let t118 = splat64(((a14 as usize).wrapping_sub((((a1.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																										t115 = bsl_w(t116, t118, t115);
																									}
																									{
																										let t119: *const u8;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t119 = 0u64 as u64 as usize as *const u8;
																										} else {
																											let t120 = shr64(x2, 32u64 as u32);
																											let t121: R<2> = lo(t120);
																											let t122 = splat((a1.wrapping_add(26u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																											let t123 = ceq_r(t122, t121);
																											let mut t124 = Z4;
																											let t125 = t117 & t123;
																											let t126 = t117 & !t123;
																											{
																												let t127 = splat64(((a15 as usize).wrapping_sub((((a1.wrapping_add(27u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																												t124 = bsl_w(t125, t127, t124);
																											}
																											{
																												let t128: *const u8;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t128 = 0u64 as u64 as usize as *const u8;
																												} else {
																													let t129 = shr64(x2, 32u64 as u32);
																													let t130: R<2> = lo(t129);
																													let t131 = splat((a1.wrapping_add(28u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																													let t132 = ceq_r(t131, t130);
																													let mut t133 = Z4;
																													let t134 = t126 & t132;
																													let t135 = t126 & !t132;
																													{
																														let t136 = splat64(((a16 as usize).wrapping_sub((((a1.wrapping_add(29u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																														t133 = bsl_w(t134, t136, t133);
																													}
																													{
																														let t137: *const u8;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t137 = 0u64 as u64 as usize as *const u8;
																														} else {
																															let t138 = shr64(x2, 32u64 as u32);
																															let t139: R<2> = lo(t138);
																															let t140 = splat((a1.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																															let t141 = ceq_r(t140, t139);
																															let mut t142 = Z4;
																															let t143 = t135 & t141;
																															let t144 = t135 & !t141;
																															{
																																let t145 = splat64(((a17 as usize).wrapping_sub((((a1.wrapping_add(31u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																t142 = bsl_w(t143, t145, t142);
																															}
																															{
																																let t146: *const u8;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t146 = 0u64 as u64 as usize as *const u8;
																																} else {
																																	let t147 = shr64(x2, 32u64 as u32);
																																	let t148: R<2> = lo(t147);
																																	let t149 = splat((a1.wrapping_add(32u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																	let t150 = ceq_r(t149, t148);
																																	let mut t151 = Z4;
																																	let t152 = t144 & t150;
																																	let t153 = t144 & !t150;
																																	{
																																		let t154 = splat64(((a18 as usize).wrapping_sub((((a1.wrapping_add(33u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																		t151 = bsl_w(t152, t154, t151);
																																	}
																																	{
																																		let t155: *const u8;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t155 = 0u64 as u64 as usize as *const u8;
																																		} else {
																																			let t156 = shr64(x2, 32u64 as u32);
																																			let t157: R<2> = lo(t156);
																																			let t158 = splat((a1.wrapping_add(34u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																			let t159 = ceq_r(t158, t157);
																																			let mut t160 = Z4;
																																			let t161 = t153 & t159;
																																			let t162 = t153 & !t159;
																																			{
																																				let t163 = splat64(((a19 as usize).wrapping_sub((((a1.wrapping_add(35u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																				t160 = bsl_w(t161, t163, t160);
																																			}
																																			{
																																				let t164: *const u8;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t164 = 0u64 as u64 as usize as *const u8;
																																				} else {
																																					let t165 = shr64(x2, 32u64 as u32);
																																					let t166: R<2> = lo(t165);
																																					let t167 = splat((a1.wrapping_add(36u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																					let t168 = ceq_r(t167, t166);
																																					let mut t169 = Z4;
																																					let t170 = t162 & t168;
																																					let t171 = t162 & !t168;
																																					{
																																						let t172 = splat64(((a20 as usize).wrapping_sub((((a1.wrapping_add(37u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																						t169 = bsl_w(t170, t172, t169);
																																					}
																																					{
																																						let t173: *const u8;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t173 = 0u64 as u64 as usize as *const u8;
																																						} else {
																																							let t174 = shr64(x2, 32u64 as u32);
																																							let t175: R<2> = lo(t174);
																																							let t176 = splat((a1.wrapping_add(38u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																							let t177 = ceq_r(t176, t175);
																																							let mut t178 = Z4;
																																							let t179 = t171 & t177;
																																							let t180 = t171 & !t177;
																																							{
																																								let t181 = splat64(((a21 as usize).wrapping_sub((((a1.wrapping_add(39u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																								t178 = bsl_w(t179, t181, t178);
																																							}
																																							{
																																								let t182: *const u8;
																																								if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								} else {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								}
																																								let t183 = splat64(t182 as usize as u64);
																																								t178 = bsl_w(t180, t183, t178);
																																							}
																																							let t184 = (bits(&t171).trailing_zeros() as usize).min(7);
																																							let t185 = words4(t178);
																																							t173 = { let j = t184; (((t185[8 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8) };
																																						}
																																						let t186 = splat64(t173 as usize as u64);
																																						t169 = bsl_w(t171, t186, t169);
																																					}
																																					let t187 = (bits(&t162).trailing_zeros() as usize).min(7);
																																					let t188 = words4(t169);
																																					t164 = { let j = t187; (((t188[8 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8) };
																																				}
																																				let t189 = splat64(t164 as usize as u64);
																																				t160 = bsl_w(t162, t189, t160);
																																			}
																																			let t190 = (bits(&t153).trailing_zeros() as usize).min(7);
																																			let t191 = words4(t160);
																																			t155 = { let j = t190; (((t191[8 + j] as u64) << 32 | t191[j] as u64) as usize as *const u8) };
																																		}
																																		let t192 = splat64(t155 as usize as u64);
																																		t151 = bsl_w(t153, t192, t151);
																																	}
																																	let t193 = (bits(&t144).trailing_zeros() as usize).min(7);
																																	let t194 = words4(t151);
																																	t146 = { let j = t193; (((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8) };
																																}
																																let t195 = splat64(t146 as usize as u64);
																																t142 = bsl_w(t144, t195, t142);
																															}
																															let t196 = (bits(&t135).trailing_zeros() as usize).min(7);
																															let t197 = words4(t142);
																															t137 = { let j = t196; (((t197[8 + j] as u64) << 32 | t197[j] as u64) as usize as *const u8) };
																														}
																														let t198 = splat64(t137 as usize as u64);
																														t133 = bsl_w(t135, t198, t133);
																													}
																													let t199 = (bits(&t126).trailing_zeros() as usize).min(7);
																													let t200 = words4(t133);
																													t128 = { let j = t199; (((t200[8 + j] as u64) << 32 | t200[j] as u64) as usize as *const u8) };
																												}
																												let t201 = splat64(t128 as usize as u64);
																												t124 = bsl_w(t126, t201, t124);
																											}
																											let t202 = (bits(&t117).trailing_zeros() as usize).min(7);
																											let t203 = words4(t124);
																											t119 = { let j = t202; (((t203[8 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8) };
																										}
																										let t204 = splat64(t119 as usize as u64);
																										t115 = bsl_w(t117, t204, t115);
																									}
																									let t205 = (bits(&t108).trailing_zeros() as usize).min(7);
																									let t206 = words4(t115);
																									t110 = { let j = t205; (((t206[8 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8) };
																								}
																								let t207 = splat64(t110 as usize as u64);
																								t106 = bsl_w(t108, t207, t106);
																							}
																							let t208 = (bits(&t99).trailing_zeros() as usize).min(7);
																							let t209 = words4(t106);
																							t101 = { let j = t208; (((t209[8 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8) };
																						}
																						let t210 = splat64(t101 as usize as u64);
																						t97 = bsl_w(t99, t210, t97);
																					}
																					let t211 = (bits(&t90).trailing_zeros() as usize).min(7);
																					let t212 = words4(t97);
																					t92 = { let j = t211; (((t212[8 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8) };
																				}
																				let t213 = splat64(t92 as usize as u64);
																				t88 = bsl_w(t90, t213, t88);
																			}
																			let t214 = (bits(&t81).trailing_zeros() as usize).min(7);
																			let t215 = words4(t88);
																			t83 = { let j = t214; (((t215[8 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8) };
																		}
																		let t216 = splat64(t83 as usize as u64);
																		t79 = bsl_w(t81, t216, t79);
																	}
																	let t217 = (bits(&t72).trailing_zeros() as usize).min(7);
																	let t218 = words4(t79);
																	t74 = { let j = t217; (((t218[8 + j] as u64) << 32 | t218[j] as u64) as usize as *const u8) };
																}
																let t219 = splat64(t74 as usize as u64);
																t70 = bsl_w(t72, t219, t70);
															}
															let t220 = (bits(&t63).trailing_zeros() as usize).min(7);
															let t221 = words4(t70);
															t65 = { let j = t220; (((t221[8 + j] as u64) << 32 | t221[j] as u64) as usize as *const u8) };
														}
														let t222 = splat64(t65 as usize as u64);
														t61 = bsl_w(t63, t222, t61);
													}
													let t223 = (bits(&t54).trailing_zeros() as usize).min(7);
													let t224 = words4(t61);
													t56 = { let j = t223; (((t224[8 + j] as u64) << 32 | t224[j] as u64) as usize as *const u8) };
												}
												let t225 = splat64(t56 as usize as u64);
												t52 = bsl_w(t54, t225, t52);
											}
											let t226 = (bits(&t45).trailing_zeros() as usize).min(7);
											let t227 = words4(t52);
											t47 = { let j = t226; (((t227[8 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8) };
										}
										let t228 = splat64(t47 as usize as u64);
										t43 = bsl_w(t45, t228, t43);
									}
									let t229 = (bits(&t36).trailing_zeros() as usize).min(7);
									let t230 = words4(t43);
									t38 = { let j = t229; (((t230[8 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8) };
								}
								let t231 = splat64(t38 as usize as u64);
								t34 = bsl_w(t36, t231, t34);
							}
							let t232 = (bits(&t27).trailing_zeros() as usize).min(7);
							let t233 = words4(t34);
							t29 = { let j = t232; (((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8) };
						}
						let t234 = splat64(t29 as usize as u64);
						t25 = bsl_w(t27, t234, t25);
					}
					let t235 = (bits(&t18).trailing_zeros() as usize).min(7);
					let t236 = words4(t25);
					t20 = { let j = t235; (((t236[8 + j] as u64) << 32 | t236[j] as u64) as usize as *const u8) };
				}
				let t237 = splat64(t20 as usize as u64);
				t16 = bsl_w(t18, t237, t16);
			}
			let t238 = (bits(&t9).trailing_zeros() as usize).min(7);
			let t239 = words4(t16);
			t11 = { let j = t238; (((t239[8 + j] as u64) << 32 | t239[j] as u64) as usize as *const u8) };
		}
		let t240 = splat64(t11 as usize as u64);
		t7 = bsl_w(t9, t240, t7);
	}
	let t241: R<2> = lo(x2);
	let t242: R<2> = lo(t241);
	res = t7 + cat_w(t242, Z2);
	return res;
}

/// `consolidate_count_inner`.
pub(super) unsafe fn i6385b73828eb9249(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x38_0: *const u8 = core::ptr::null();
	let mut x38_24: u32 = 0;
	let mut x38_28: u32 = 0;
	let mut x38_32: u32 = 0;
	let mut x37_204: u32 = 0;
	let mut x44 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i99fb3ac0f42751bf(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	x37_204 = (t16.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t17, x37_204);
	x38_0 = (t18.as_ptr() as *const *const u8).read_unaligned();
	x38_24 = (t18.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x38_28 = (t18.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x38_32 = (t18.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = 0u32;
	x41 = 0u32;
	x42 = 0u32;
	loop {
		if !(x42 < 64u32) { break; }
		x43 = x30.wrapping_add(x35.wrapping_mul(64u32).wrapping_add(x42));
		let t19 = iota(x30.wrapping_add(x42));
		let t20 = splat(64u32);
		let t21 = clt_r(t19, t20);
		let t22 = iota(x43);
		let t23 = splat(x37_204);
		let t24 = clt_r(t22, t23);
		let t25 = t21 & t24;
		let mut t26 = Z2;
		let t27 = !t25;
		if any(&t25) {
			let t28: R<2>;
			if (4u32) == 4u32 && ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
				let t29 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
				t28 = R(core::array::from_fn(|r| vld1q_u32((t29 as *const u32).add(4 * r))));
			} else {
				let mut t30 = Z2;
				if ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
					let t31 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
					let t32 = (4u32 as usize) * 1;
					t30 = ldj_u32(|j| t31.add(j * t32) as *const u8);
				} else {
					let t33: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x43.wrapping_mul(4u32).wrapping_add(x38_24)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t34 = ix_on(t25, t33);
					t30 = ld_u32(x38_0 as *const u8, t34, 1);
				}
				t28 = t30;
			}
			t26 = bsl_r(t25, t28, t26);
		}
		{
			let t35 = splat(0i32 as u32);
			t26 = bsl_r(t27, t35, t26);
		}
		x44 = t26;
		let t36 = splat(0i32 as u32);
		let t37 = cne_r(x44, t36);
		let mut t38 = Z2;
		let t39 = !t37;
		{
			let t40 = splat(1u32);
			t38 = bsl_r(t37, t40, t38);
		}
		{
			let t41 = Z2;
			t38 = bsl_r(t39, t41, t38);
		}
		let t42 = i36dc43b142ddab40(l, lid0, splat(u32::MAX), t38, x30, x31, arg29);
		x40 = x40.wrapping_add(t42);
		let t43: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x44[r]), vreinterpretq_s32_u32(t36[r]))));
		let mut t44 = Z2;
		let t45 = !t43;
		{
			let t46 = splat(1u32);
			t44 = bsl_r(t43, t46, t44);
		}
		{
			let t47 = Z2;
			t44 = bsl_r(t45, t47, t44);
		}
		let t48 = i36dc43b142ddab40(l, lid0, splat(u32::MAX), t44, x30, x31, arg29);
		x41 = x41.wrapping_add(t48);
		x42 = x42.wrapping_add(x31);
	}
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t49 = iota(x30);
		let t50 = Z2;
		let t51 = ceq_r(t49, t50);
		let t52 = live & t51;
		{
			if any(&t52) { (x38_0.wrapping_add((x38_28.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x40); }
			if any(&t52) { (x38_0.wrapping_add((x38_32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x41); }
		}
	}
}

/// `layer_get`.
pub(super) unsafe fn i63869f11c9254b44(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 280);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 280);
	res = iafb2cfadabd7f763(l, lid0, live, t4, x1, x2);
	return res;
}

/// `n_out`.
pub(super) unsafe fn i64061235876550ca(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `docs_len`.
#[inline]
pub(super) unsafe fn i6416d751ff0676a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn i6480e056465cad7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = i71ceda5bf5278232(l, lid0, live, x0, x4, x6);
	let t0: R<4>;
	let t1 = bits(&live);
	let mut t2 = [0u32; 16];
	let mut t3 = t1;
	while t3 != 0 {
		let j = t3.trailing_zeros() as usize;
		t3 &= t3 - 1;
		let t4 = ic8eea3aa1b823a87(l, lid0, x0, x8, x7, x5);
		t2[j] = vgetq_lane_u32::<0>(t4[0]);
		t2[8 + j] = vgetq_lane_u32::<0>(t4[2]);
	}
	t0 = regs4(t2);
	x9 = t0;
	res = x9;
	return res;
}

/// `sk_sign`.
#[inline]
pub(super) unsafe fn i64c2240d64edb36c(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0: i32;
	if ((((x0) & (1u64))) == (0u64)) {
		t0 = 1i32;
	} else {
		t0 = -1i32;
	}
	res = t0;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i65137e85482f52db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn i6521938dfcb56c71(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i99fb3ac0f42751bf(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_204);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `intern_place`.
pub(super) unsafe fn i6539dc1390e92472(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		i77a37cc8c881b22a(l, lid0, x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	ifd980862627f80c9(l, lid0, x0, 56u32, x4.wrapping_add(x3));
	ifd980862627f80c9(l, lid0, x0, 40u32, x5.wrapping_add(x6));
	ifd980862627f80c9(l, lid0, x0, 32u32, x2.wrapping_add(x3));
}

/// `consolidate_rowsout_items_n`.
pub(super) unsafe fn i65607c424bde49e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i99fb3ac0f42751bf(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i2c6ada84f6583d69(l, lid0, live, t0.as_ptr());
		let t7 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `merge_pscan_items_n`.
pub(super) unsafe fn i65ba96c3c3b19c8b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i99fb3ac0f42751bf(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_204);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i65d3f2a85b7d1d24(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ia54a9013a1cc19ff(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn i65fd08b37738ca46(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let [mut x44, mut x46] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = i37de4d65f9a48ba9(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x38);
	let t16 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t16 as u64);
	if !(t17) {
		return;
	}
	let t18 = iota(x30);
	let t19 = Z2;
	let t20 = ceq_r(t18, t19);
	let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t20[r])));
	if any(&t21) {
		let t22: R<4>;
		let t23 = bits(&t21);
		let mut t24 = [0u32; 16];
		let mut t25 = t23;
		while t25 != 0 {
			let j = t25.trailing_zeros() as usize;
			t25 &= t25 - 1;
			let t26 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27: u64 = t26 as usize as u64;
			t24[j] = t27 as u32;
			t24[8 + j] = (t27 >> 32) as u32;
		}
		t22 = regs4(t24);
		let t28 = i617288eb7810a06e(l, lid0, t21, t22);
		x42 = 0u32;
		loop {
			if !(x42 < 3u32) { break; }
			let t29: R<2>;
			let t30 = bits(&t21);
			let mut t31 = [0u32; 8];
			let mut t32 = t30;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i45693f05a5128d5e(l, lid0, x39);
				t31[j] = t33;
			}
			t29 = regs2(t31);
			let t34 = splat(3u32);
			let t35 = t29 - t34;
			let t36 = splat(x42);
			let t37 = t35 + t36;
			let t38 = i2e3e7e94b9cf091a(l, lid0, t21, x39, t37);
			let t39: R<4>;
			let t40 = bits(&t21);
			let mut t41 = [0u32; 16];
			let mut t42 = t40;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = ((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t44 = i1b8fa8f1bc776644(l, lid0, splat(u32::MAX), t43);
				t41[j] = vgetq_lane_u32::<0>(t44[0]);
				t41[8 + j] = vgetq_lane_u32::<0>(t44[2]);
			}
			t39 = regs4(t41);
			let t45: R<2>;
			let t46 = bits(&t21);
			let t47 = words4(t39);
			let mut t48 = [0u32; 8];
			let mut t49 = t46;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t28.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t51: *const u8 = ((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t52 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t50, t51, (t47[8 + j] as u64) << 32 | t47[j] as u64);
				t48[j] = vgetq_lane_u32::<0>(t52[0]);
			}
			t45 = regs2(t48);
			x44 = t45;
			let t53 = splat(4294967295u32);
			let t54 = ceq_r(x44, t53);
			let mut t55 = Z2;
			let t56 = t21 & t54;
			let t57 = t21 & !t54;
			{
				t55 = bsl_r(t56, t19, t55);
			}
			{
				t55 = bsl_r(t57, x44, t55);
			}
			let t58 = bits(&t21);
			if t58 != 0 {
			    let j = 31 - t58.leading_zeros() as usize;
			    (x37.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x42)) as u64) as usize) as *mut u32).write_unaligned(words2(t55)[j]);
			}
			let t59 = x42;
			x42 = x42.wrapping_add(1u32);
		}
	}
	let t60 = if13698059fe55bbc(l, lid0, t0.as_ptr(), x38, x39, x35);
	x46 = t19;
	x47 = ia56b5fefb5e57ff7(l, lid0, t0.as_ptr(), x38, x35);
	x48 = x30;
	loop {
		let t61 = iota(x48);
		let t62 = splat(x47);
		let t63 = clt_r(t61, t62);
		if !all(&t63) { break; }
		let t64 = i99281011cafa7cca(l, lid0, splat(u32::MAX), t60.as_ptr(), x48);
		let mut t65 = Z2;
		let t66 = !t64;
		{
			let t67 = splat(1u32);
			t65 = bsl_r(t64, t67, t65);
		}
		{
			t65 = bsl_r(t66, t19, t65);
		}
		x46 = x46 + t65;
		x48 = x48.wrapping_add(x31);
	}
	let mut t68 = live;
	loop {
		let t69 = iota(x48);
		let t70 = splat(x47);
		let t71 = clt_r(t69, t70);
		t68 = t68 & t71;
		if !any(&t68) { break; }
		let t72: R<2>;
		let t73 = bits(&t68);
		if t73.count_ones() <= 2 {
			let mut t74 = [0u32; 8];
			let mut t75 = t73;
			while t75 != 0 {
				let j = t75.trailing_zeros() as usize;
				t75 &= t75 - 1;
				let t76 = icd8ee780cb60e318(l, lid0, t60.as_ptr(), x48.wrapping_add(j as u32));
				t74[j] = vgetq_lane_u32::<0>(t76[0]);
			}
			t72 = regs2(t74);
		} else {
			t72 = i99281011cafa7cca(l, lid0, t68, t60.as_ptr(), x48);
		}
		let mut t77 = Z2;
		let t78 = t68 & t72;
		let t79 = t68 & !t72;
		{
			let t80 = splat(1u32);
			t77 = bsl_r(t78, t80, t77);
		}
		{
			t77 = bsl_r(t79, t19, t77);
		}
		let t81 = x46 + t77;
		x46 = bsl_r(t68, t81, x46);
		let t82 = t68 & live;
		x48 = x48.wrapping_add(x31);
	}
	let t83 = i36dc43b142ddab40(l, lid0, splat(u32::MAX), x46, x30, x31, arg29);
	x46 = splat(t83);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t84 = ceq_r(t18, t19);
		let t85 = live & t84;
		{
			let t86 = bits(&t85);
			if t86 != 0 {
			    let j = 31 - t86.leading_zeros() as usize;
			    (x37.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(words2(x46)[j]);
			}
		}
	}
}

/// `consolidate_sketch_inner`.
pub(super) unsafe fn i66869c6ed6a91de3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i99fb3ac0f42751bf(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if1399f5034d8e8e1(l, lid0, t16.as_ptr(), x39, t19, x35, x30, x31, arg29, arg29_x28, arg5);
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i6779a41b63353558(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i67a59793b4c671ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i37d8bae8a687f37a(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `ukl_sg_sum`.
#[inline]
pub(super) unsafe fn i67b9bdc4ea8e86ce(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i07894f43a3499c32(l, lid0, live, x0);
	return res;
}

/// `k0_start`.
pub(super) unsafe fn i6845239a470c3bea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = ia4ac07dfdbc72a06(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `sk_page_at`.
pub(super) unsafe fn i68763132ef77cfc5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2 = t0 & t1;
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4 = t2 & t3;
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8: R<2> = lo(x2);
		t5 = bsl_r(t6, t8, t5);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = bsl_r(t7, t9, t5);
	}
	res = t5;
	return res;
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn i6890b144d497cc79(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i99fb3ac0f42751bf(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ia6023b791ea6df9c(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = i2c6ada84f6583d69(l, lid0, live, t12.as_ptr());
		let t17 = i5530df9743aa1ba0(l, lid0, live, t14.as_ptr());
		let t18 = i53667d1c4fe1f209(l, lid0, live, t15, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t16.as_ptr() as *const u32).read_unaligned().wrapping_mul(t17));
		let t19 = i09079509f58307b1(l, lid0, live, t14.as_ptr());
		x37 = i87c56e5e4d20cdae(l, lid0, live, (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, t19);
		let t20 = splat(x37);
		let t21 = clt_r(t1, t20);
		let t22 = live & t21;
		if any(&t22) {
			let t23 = id589ca3b593926d4(l, lid0, t22, t14.as_ptr());
			let t24: R<2>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i09079509f58307b1(l, lid0, splat(u32::MAX), t14.as_ptr());
					t26[j] = t28;
				}
				t24 = regs2(t26);
			} else {
				let t29 = i09079509f58307b1(l, lid0, t22, t14.as_ptr());
				t24 = splat(t29);
			}
			let t30 = bits(&t22);
			if t30.count_ones() <= 2 {
				let t31 = words2(t24);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i61293251d7a0c423(l, lid0, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t31[j], x32.wrapping_add(j as u32));
				}
			} else {
				i147b1cfd5e92e517(l, lid0, t22, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t24, x32);
			}
		}
		let t33 = live & !t21;
		if any(&t33) {
			let t34 = i3b6687d600daf5aa(l, lid0, t33, t12.as_ptr(), x35);
			let t35 = ia0d6f03f6fdd3f19(l, lid0, t33, t18.as_ptr(), t34.as_ptr());
			let t36 = i2c6ada84f6583d69(l, lid0, t33, t12.as_ptr());
			let t37: R<2>;
			let t38 = bits(&t33);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t14.as_ptr());
					t39[j] = t41;
				}
				t37 = regs2(t39);
			} else {
				let t42 = i5530df9743aa1ba0(l, lid0, t33, t14.as_ptr());
				t37 = splat(t42);
			}
			let t43 = splat((t36.as_ptr() as *const u32).read_unaligned());
			let t44 = t43 * t37;
			let t45 = bits(&t33);
			if t45.count_ones() <= 2 {
				let t46 = words2(t44);
				let mut t47 = t45;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					i0c8ec131a868d86a(l, lid0, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t46[j], x32.wrapping_sub(x37).wrapping_add(j as u32));
				}
			} else {
				i0fdc0a6d0fda00f8(l, lid0, t33, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t44, x32.wrapping_sub(x37));
			}
		}
	}
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i691618aaef82c3ae(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cache_next`.
#[inline]
pub(super) unsafe fn i691bc2074e04df60(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i69258db8de87d815(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = ia975813338210da9(l, lid0, live, &mut (*x0), x1, 7u32);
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

/// `cache_sizes`.
pub(super) unsafe fn i69825a8425b8a772(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i698b783e868e922c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = ia07bc013d981ae5e(l, lid0, live, x0, x1, x2, x3);
	let t0 = ic3f5a9b7f33a896f(l, lid0, live, x0, x1, x2, x3);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x4);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `sk_few_remove`.
pub(super) unsafe fn i69fb0dbee3ba0dd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4 = t0 & t3;
		if any(&t4) {
			t2 = t2 | t4;
		}
		let t5: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t5, t6, res);
				live = live & !t5;
			}
			let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t2[r])));
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = bsl_w(t7, t9, res);
				live = live & !t7;
			}
		}
		let t10 = t0 & live;
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t12, res);
		live = live & !live;
	}
	res
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i6a2c7642cf72ecb8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i4d269cc9a0e30538(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i4d269cc9a0e30538(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `delta_wide_grid`.
pub(super) unsafe fn i6a5329ccc31de9e1(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = ib7148355ebd9a2e6(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `merge_stats_items_n`.
pub(super) unsafe fn i6a5a329a88f8d247(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i99fb3ac0f42751bf(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = ib8d61d524b324278(l, lid0, live, t0.as_ptr());
		let t6 = ie2154e8c23f0b53a(l, lid0, live, x8, t5);
		t4 = i3985493897ff55d0(l, lid0, live, t6.as_ptr());
	}
	res = t4;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i6a808c8073aedd99(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = if6160b2db2656004(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i42ddca24e114268e(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x1);
			let t9 = splat(x7);
			let t10 = i823b3aff1c69a302(l, lid0, t6, x0, t8, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = bsl_r(t6, t12, x6);
			let t13 = t6 & live;
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15 = !x6;
		let t16 = t2 & t15;
		if any(&t16) {
			t5 = t5 | t16;
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t17) {
			let t18 = splat(x1);
			let t19 = splat(4u32);
			let t20 = i823b3aff1c69a302(l, lid0, t17, x0, t18, x5, t19);
			let t21: R<2> = lo(t20);
			(*x3)[0] = bsl_r(t17, t21, (*x3)[0]);
			let t22 = splat(x1);
			let t23 = splat(5u32);
			let t24 = i823b3aff1c69a302(l, lid0, t17, x0, t22, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[1] = bsl_r(t17, t25, (*x3)[1]);
			let t26 = splat(x1);
			let t27 = splat(6u32);
			let t28 = i823b3aff1c69a302(l, lid0, t17, x0, t26, x5, t27);
			let t29: R<2> = lo(t28);
			(*x3)[2] = bsl_r(t17, t29, (*x3)[2]);
			let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t17, t30, res);
			live = live & !t17;
		}
		let t31 = t2 & live;
		let t32 = i42ddca24e114268e(l, lid0, t31, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t31, t32, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t33, res);
		live = live & !live;
	}
	res
}

/// `row_is`.
pub(super) unsafe fn i6a8de1f419719031(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = ia3b1b984ff61bdd8(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = i299938804ea98cac(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i165d38e88797de65(l, lid0, t0, x0b, x0i, x3, t5);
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

/// `state_get`.
#[inline]
pub(super) unsafe fn i6b2db67e553c4c3f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i13a8909b694599a7(l, lid0, live, x0, x1, x2);
	let t1 = i8a22c0d35d8a3e06(l, lid0, live, x0, t0);
	res = i4a404739023fb32e(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn i6bfa34284e90deaa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6 = words2(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		let t8 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t7, t8, x2);
	}
	let t9: R<2> = lo(x2);
	let t10: R<2> = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t11 = splat(1u32);
	let t12 = x1 + t11;
	let t13 = x1;
	x1 = t12;
	let t14 = words2(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn i6c164a404f051413(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let [mut x42, mut x48, mut x49_0, mut x49_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = i37de4d65f9a48ba9(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x38);
	x41 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
	let t16 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
	let t17: u32;
	if ((x41) > (0u32)) {
		t17 = x41;
	} else {
		t17 = 1u32;
	}
	let t18 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t16.wrapping_add(40u32.wrapping_mul(t17)) as u64);
	if !(t18) {
		return;
	}
	let t19 = Z2;
	x42 = t19;
	x43 = 0u32;
	loop {
		if !(x43 < x35) { break; }
		let t20 = splat((x37.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x43)) as u64) as usize) as *const u32).read_unaligned());
		x42 = x42 + t20;
		let t21 = x43;
		x43 = x43.wrapping_add(1u32);
	}
	let t22 = if13698059fe55bbc(l, lid0, t0.as_ptr(), x38, x39, x35);
	x45 = ia56b5fefb5e57ff7(l, lid0, t0.as_ptr(), x38, x35);
	x46 = 0u32;
	loop {
		if !(x46 < x45) { break; }
		x47 = x30.wrapping_add(x46);
		let t23 = iota(x47);
		let t24 = splat(x45);
		let t25 = clt_r(t23, t24);
		let mut t26: R<2> = t25;
		if any(&t25) {
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = icd8ee780cb60e318(l, lid0, t22.as_ptr(), x47.wrapping_add(j as u32));
					t29[j] = vgetq_lane_u32::<0>(t31[0]);
				}
				t27 = regs2(t29);
			} else {
				t27 = i99281011cafa7cca(l, lid0, t25, t22.as_ptr(), x47);
			}
			t26 = bsl_r(t25, t27, t26);
		}
		x48 = t26;
		let mut t32 = Z2;
		let t33 = !x48;
		{
			let t34 = splat(1u32);
			t32 = bsl_r(x48, t34, t32);
		}
		{
			t32 = bsl_r(t33, t19, t32);
		}
		let t35 = i44a0ad7e9764c1b8(l, lid0, splat(u32::MAX), t32, x30, x31, arg29);
		let t36 = iota(0u32);
		x49_0 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 8);
		x49_4 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(4) as *const u8, t36, 8);
		{
			let t37: R<2>;
			let t38 = bits(&x48);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
					t39[j] = t41;
				}
				t37 = regs2(t39);
			} else {
				let t42 = ia4ac07dfdbc72a06(l, lid0, x48, x40);
				t37 = splat(t42);
			}
			let t43: R<2>;
			let t44 = bits(&x48);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 8];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
					t45[j] = t47;
				}
				t43 = regs2(t45);
			} else {
				let t48 = i1bb0b02f9dad0f9f(l, lid0, x48, x37, x40);
				t43 = splat(t48);
			}
			let t49 = splat(32u32);
			let t50 = t49 * t43;
			let t51 = t37 + t50;
			let t52 = x42 + x49_0;
			let t53 = splat(2u32);
			let t54 = t53 * t52;
			let t55 = t54 + t19;
			let t56 = splat(4u32);
			let t57 = t56 * t55;
			let t58 = t51 + t57;
			let t59 = splat(x35);
			let t60 = words2(t58);
			stj_u32(x48, t59, |j| (x37 as *mut u8).add(t60[j] as usize * 1));
			let t61: R<2>;
			let t62 = bits(&x48);
			if t62.count_ones() <= 2 {
				let mut t63 = [0u32; 8];
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
					t63[j] = t65;
				}
				t61 = regs2(t63);
			} else {
				let t66 = ia4ac07dfdbc72a06(l, lid0, x48, x40);
				t61 = splat(t66);
			}
			let t67: R<2>;
			let t68 = bits(&x48);
			if t68.count_ones() <= 2 {
				let mut t69 = [0u32; 8];
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
					t69[j] = t71;
				}
				t67 = regs2(t69);
			} else {
				let t72 = i1bb0b02f9dad0f9f(l, lid0, x48, x37, x40);
				t67 = splat(t72);
			}
			let t73 = t49 * t67;
			let t74 = t61 + t73;
			let t75 = x42 + x49_0;
			let t76 = t53 * t75;
			let t77 = splat(1u32);
			let t78 = t76 + t77;
			let t79 = t56 * t78;
			let t80 = t74 + t79;
			let t81 = words2(t80);
			stj_u32(x48, t23, |j| (x37 as *mut u8).add(t81[j] as usize * 1));
		}
		x42 = x42 + x49_4;
		x46 = x46.wrapping_add(x31);
	}
}

/// `k0_item`.
pub(super) unsafe fn i6c66c86a27ddcaa9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4: &mut [R<4>; 25], x5: &mut R<2>) -> R<2> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i37de4d65f9a48ba9(l, lid0, live, x0, arg2);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t1 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3 = t2 * x3;
	let t4 = Z2;
	let t5 = t3 + t4;
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9 = t8 + t7;
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t11, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t12 = i39ae881448598df4(l, lid0, live, x0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = bsl_w(live, t15, (*x4)[0]);
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = bsl_w(live, t17, (*x4)[1]);
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = bsl_w(live, t19, (*x4)[2]);
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = bsl_w(live, t21, (*x4)[3]);
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = bsl_w(live, t23, (*x4)[4]);
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = bsl_w(live, t25, (*x4)[5]);
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = bsl_w(live, t27, (*x4)[6]);
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = bsl_w(live, t29, (*x4)[7]);
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = bsl_w(live, t31, (*x4)[8]);
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = bsl_w(live, t33, (*x4)[9]);
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = bsl_w(live, t35, (*x4)[10]);
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = bsl_w(live, t37, (*x4)[11]);
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = bsl_w(live, t39, (*x4)[12]);
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = bsl_w(live, t41, (*x4)[13]);
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = bsl_w(live, t43, (*x4)[14]);
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = bsl_w(live, t45, (*x4)[15]);
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = bsl_w(live, t47, (*x4)[16]);
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = bsl_w(live, t49, (*x4)[17]);
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = bsl_w(live, t51, (*x4)[18]);
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = bsl_w(live, t53, (*x4)[19]);
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = bsl_w(live, t55, (*x4)[20]);
	let t56 = i0f38248479890c42(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	(*x4)[21] = bsl_w(live, t56, (*x4)[21]);
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = bsl_w(live, t57, (*x4)[22]);
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = bsl_w(live, t58, (*x4)[23]);
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = bsl_w(live, t59, (*x4)[24]);
	let t60 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t61 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t62 = t2 * x3;
	let t63 = splat(1u32);
	let t64 = t62 + t63;
	let t65 = t6 * t64;
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67 = t66 + t65;
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn i6cba26f6871f0848(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i4806c72dafff9615(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i4806c72dafff9615(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `clif_rows_width`.
pub(super) unsafe fn i6cd2522239985681(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = Z2;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = i20806e5a1a1214f9(l, lid0, live, t0, x3, t1);
	let t2 = ix_on(live, x5);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	res = x6;
	return res;
}

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn i6e364d2c33161f10(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i75de085b8cc685bf(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i75de085b8cc685bf(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

