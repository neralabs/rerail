//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `blk`.
pub(super) unsafe fn i722fb90b65ee32d6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 352);
	let t3 = ic13d6738071b550a(l, lid0, live, t2, x1);
	let t4 = t3 + splat64(16u64);
	x2 = lda_u64(t4, live);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t5, 352);
	let t7 = t6 + splat64(0u64.wrapping_mul(4u64));
	let t8 = lda_u32(t7, live);
	let t9 = shr64(x2, 32u64 as u32);
	let t10: R<2> = lo(t9);
	let t11 = ceq_r(t8, t10);
	let mut t12 = Z4;
	let t13 = live & t11;
	let t14 = live & !t11;
	if any(&t13) {
		let t15 = ix_on(t13, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 352);
		let t17 = ix_on(t13, t0);
		let t18 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t17, 352);
		let t19 = t18 + splat64(1u64.wrapping_mul(4u64));
		let t20 = lda_u32(t19, t13);
		let t21: R<2> = lo(t20);
		let t22 = t16 - cat_w(t21, Z2);
		t12 = bsl_w(t13, t22, t12);
	}
	if any(&t14) {
		let t23 = ix_on(t14, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t23, 352);
		let t25 = t24 + splat64(0u64.wrapping_mul(4u64));
		let t26 = lda_u32(t25, t14);
		let t27 = Z2;
		let t28 = ceq_r(t26, t27);
		let mut t29 = Z4;
		let t30 = t14 & t28;
		let t31 = t14 & !t28;
		{
			let t32 = splat64(0u64);
			t29 = bsl_w(t30, t32, t29);
		}
		if any(&t31) {
			let t33 = ix_on(t31, t0);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t33, 352);
			let t35 = t34 + splat64(2u64.wrapping_mul(4u64));
			let t36 = lda_u32(t35, t31);
			let t37 = shr64(x2, 32u64 as u32);
			let t38: R<2> = lo(t37);
			let t39 = ceq_r(t36, t38);
			let mut t40 = Z4;
			let t41 = t31 & t39;
			let t42 = t31 & !t39;
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t43, 352);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t45, 352);
				let t47 = t46 + splat64(3u64.wrapping_mul(4u64));
				let t48 = lda_u32(t47, t41);
				let t49: R<2> = lo(t48);
				let t50 = t44 - cat_w(t49, Z2);
				t40 = bsl_w(t41, t50, t40);
			}
			if any(&t42) {
				let t51 = ix_on(t42, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t51, 352);
				let t53 = t52 + splat64(2u64.wrapping_mul(4u64));
				let t54 = lda_u32(t53, t42);
				let t55 = ceq_r(t54, t27);
				let mut t56 = Z4;
				let t57 = t42 & t55;
				let t58 = t42 & !t55;
				{
					let t59 = splat64(0u64);
					t56 = bsl_w(t57, t59, t56);
				}
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t60, 352);
					let t62 = t61 + splat64(4u64.wrapping_mul(4u64));
					let t63 = lda_u32(t62, t58);
					let t64 = shr64(x2, 32u64 as u32);
					let t65: R<2> = lo(t64);
					let t66 = ceq_r(t63, t65);
					let mut t67 = Z4;
					let t68 = t58 & t66;
					let t69 = t58 & !t66;
					if any(&t68) {
						let t70 = ix_on(t68, t0);
						let t71 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t70, 352);
						let t72 = ix_on(t68, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t72, 352);
						let t74 = t73 + splat64(5u64.wrapping_mul(4u64));
						let t75 = lda_u32(t74, t68);
						let t76: R<2> = lo(t75);
						let t77 = t71 - cat_w(t76, Z2);
						t67 = bsl_w(t68, t77, t67);
					}
					if any(&t69) {
						let t78 = ix_on(t69, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t78, 352);
						let t80 = t79 + splat64(4u64.wrapping_mul(4u64));
						let t81 = lda_u32(t80, t69);
						let t82 = ceq_r(t81, t27);
						let mut t83 = Z4;
						let t84 = t69 & t82;
						let t85 = t69 & !t82;
						{
							let t86 = splat64(0u64);
							t83 = bsl_w(t84, t86, t83);
						}
						if any(&t85) {
							let t87 = ix_on(t85, t0);
							let t88 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t87, 352);
							let t89 = t88 + splat64(6u64.wrapping_mul(4u64));
							let t90 = lda_u32(t89, t85);
							let t91 = shr64(x2, 32u64 as u32);
							let t92: R<2> = lo(t91);
							let t93 = ceq_r(t90, t92);
							let mut t94 = Z4;
							let t95 = t85 & t93;
							let t96 = t85 & !t93;
							if any(&t95) {
								let t97 = ix_on(t95, t0);
								let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t97, 352);
								let t99 = ix_on(t95, t0);
								let t100 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t99, 352);
								let t101 = t100 + splat64(7u64.wrapping_mul(4u64));
								let t102 = lda_u32(t101, t95);
								let t103: R<2> = lo(t102);
								let t104 = t98 - cat_w(t103, Z2);
								t94 = bsl_w(t95, t104, t94);
							}
							if any(&t96) {
								let t105 = ix_on(t96, t0);
								let t106 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t105, 352);
								let t107 = t106 + splat64(6u64.wrapping_mul(4u64));
								let t108 = lda_u32(t107, t96);
								let t109 = ceq_r(t108, t27);
								let mut t110 = Z4;
								let t111 = t96 & t109;
								let t112 = t96 & !t109;
								{
									let t113 = splat64(0u64);
									t110 = bsl_w(t111, t113, t110);
								}
								if any(&t112) {
									let t114 = ix_on(t112, t0);
									let t115 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t114, 352);
									let t116 = t115 + splat64(8u64.wrapping_mul(4u64));
									let t117 = lda_u32(t116, t112);
									let t118 = shr64(x2, 32u64 as u32);
									let t119: R<2> = lo(t118);
									let t120 = ceq_r(t117, t119);
									let mut t121 = Z4;
									let t122 = t112 & t120;
									let t123 = t112 & !t120;
									if any(&t122) {
										let t124 = ix_on(t122, t0);
										let t125 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 352);
										let t126 = ix_on(t122, t0);
										let t127 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t126, 352);
										let t128 = t127 + splat64(9u64.wrapping_mul(4u64));
										let t129 = lda_u32(t128, t122);
										let t130: R<2> = lo(t129);
										let t131 = t125 - cat_w(t130, Z2);
										t121 = bsl_w(t122, t131, t121);
									}
									if any(&t123) {
										let t132 = ix_on(t123, t0);
										let t133 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t132, 352);
										let t134 = t133 + splat64(8u64.wrapping_mul(4u64));
										let t135 = lda_u32(t134, t123);
										let t136 = ceq_r(t135, t27);
										let mut t137 = Z4;
										let t138 = t123 & t136;
										let t139 = t123 & !t136;
										{
											let t140 = splat64(0u64);
											t137 = bsl_w(t138, t140, t137);
										}
										if any(&t139) {
											let t141 = ix_on(t139, t0);
											let t142 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t141, 352);
											let t143 = t142 + splat64(10u64.wrapping_mul(4u64));
											let t144 = lda_u32(t143, t139);
											let t145 = shr64(x2, 32u64 as u32);
											let t146: R<2> = lo(t145);
											let t147 = ceq_r(t144, t146);
											let mut t148 = Z4;
											let t149 = t139 & t147;
											let t150 = t139 & !t147;
											if any(&t149) {
												let t151 = ix_on(t149, t0);
												let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t151, 352);
												let t153 = ix_on(t149, t0);
												let t154 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t153, 352);
												let t155 = t154 + splat64(11u64.wrapping_mul(4u64));
												let t156 = lda_u32(t155, t149);
												let t157: R<2> = lo(t156);
												let t158 = t152 - cat_w(t157, Z2);
												t148 = bsl_w(t149, t158, t148);
											}
											if any(&t150) {
												let t159 = ix_on(t150, t0);
												let t160 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t159, 352);
												let t161 = t160 + splat64(10u64.wrapping_mul(4u64));
												let t162 = lda_u32(t161, t150);
												let t163 = ceq_r(t162, t27);
												let mut t164 = Z4;
												let t165 = t150 & t163;
												let t166 = t150 & !t163;
												{
													let t167 = splat64(0u64);
													t164 = bsl_w(t165, t167, t164);
												}
												if any(&t166) {
													let t168 = ix_on(t166, t0);
													let t169 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t168, 352);
													let t170 = t169 + splat64(12u64.wrapping_mul(4u64));
													let t171 = lda_u32(t170, t166);
													let t172 = shr64(x2, 32u64 as u32);
													let t173: R<2> = lo(t172);
													let t174 = ceq_r(t171, t173);
													let mut t175 = Z4;
													let t176 = t166 & t174;
													let t177 = t166 & !t174;
													if any(&t176) {
														let t178 = ix_on(t176, t0);
														let t179 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t178, 352);
														let t180 = ix_on(t176, t0);
														let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t180, 352);
														let t182 = t181 + splat64(13u64.wrapping_mul(4u64));
														let t183 = lda_u32(t182, t176);
														let t184: R<2> = lo(t183);
														let t185 = t179 - cat_w(t184, Z2);
														t175 = bsl_w(t176, t185, t175);
													}
													if any(&t177) {
														let t186 = ix_on(t177, t0);
														let t187 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t186, 352);
														let t188 = t187 + splat64(12u64.wrapping_mul(4u64));
														let t189 = lda_u32(t188, t177);
														let t190 = ceq_r(t189, t27);
														let mut t191 = Z4;
														let t192 = t177 & t190;
														let t193 = t177 & !t190;
														{
															let t194 = splat64(0u64);
															t191 = bsl_w(t192, t194, t191);
														}
														if any(&t193) {
															let t195 = ix_on(t193, t0);
															let t196 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t195, 352);
															let t197 = t196 + splat64(14u64.wrapping_mul(4u64));
															let t198 = lda_u32(t197, t193);
															let t199 = shr64(x2, 32u64 as u32);
															let t200: R<2> = lo(t199);
															let t201 = ceq_r(t198, t200);
															let mut t202 = Z4;
															let t203 = t193 & t201;
															let t204 = t193 & !t201;
															if any(&t203) {
																let t205 = ix_on(t203, t0);
																let t206 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t205, 352);
																let t207 = ix_on(t203, t0);
																let t208 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t207, 352);
																let t209 = t208 + splat64(15u64.wrapping_mul(4u64));
																let t210 = lda_u32(t209, t203);
																let t211: R<2> = lo(t210);
																let t212 = t206 - cat_w(t211, Z2);
																t202 = bsl_w(t203, t212, t202);
															}
															if any(&t204) {
																let t213 = ix_on(t204, t0);
																let t214 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t213, 352);
																let t215 = t214 + splat64(14u64.wrapping_mul(4u64));
																let t216 = lda_u32(t215, t204);
																let t217 = ceq_r(t216, t27);
																let mut t218 = Z4;
																let t219 = t204 & t217;
																let t220 = t204 & !t217;
																{
																	let t221 = splat64(0u64);
																	t218 = bsl_w(t219, t221, t218);
																}
																if any(&t220) {
																	let t222 = ix_on(t220, t0);
																	let t223 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t222, 352);
																	let t224 = t223 + splat64(16u64.wrapping_mul(4u64));
																	let t225 = lda_u32(t224, t220);
																	let t226 = shr64(x2, 32u64 as u32);
																	let t227: R<2> = lo(t226);
																	let t228 = ceq_r(t225, t227);
																	let mut t229 = Z4;
																	let t230 = t220 & t228;
																	let t231 = t220 & !t228;
																	if any(&t230) {
																		let t232 = ix_on(t230, t0);
																		let t233 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t232, 352);
																		let t234 = ix_on(t230, t0);
																		let t235 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t234, 352);
																		let t236 = t235 + splat64(17u64.wrapping_mul(4u64));
																		let t237 = lda_u32(t236, t230);
																		let t238: R<2> = lo(t237);
																		let t239 = t233 - cat_w(t238, Z2);
																		t229 = bsl_w(t230, t239, t229);
																	}
																	if any(&t231) {
																		let t240 = ix_on(t231, t0);
																		let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t240, 352);
																		let t242 = t241 + splat64(16u64.wrapping_mul(4u64));
																		let t243 = lda_u32(t242, t231);
																		let t244 = ceq_r(t243, t27);
																		let mut t245 = Z4;
																		let t246 = t231 & t244;
																		let t247 = t231 & !t244;
																		{
																			let t248 = splat64(0u64);
																			t245 = bsl_w(t246, t248, t245);
																		}
																		if any(&t247) {
																			let t249 = ix_on(t247, t0);
																			let t250 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t249, 352);
																			let t251 = t250 + splat64(18u64.wrapping_mul(4u64));
																			let t252 = lda_u32(t251, t247);
																			let t253 = shr64(x2, 32u64 as u32);
																			let t254: R<2> = lo(t253);
																			let t255 = ceq_r(t252, t254);
																			let mut t256 = Z4;
																			let t257 = t247 & t255;
																			let t258 = t247 & !t255;
																			if any(&t257) {
																				let t259 = ix_on(t257, t0);
																				let t260 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t259, 352);
																				let t261 = ix_on(t257, t0);
																				let t262 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t261, 352);
																				let t263 = t262 + splat64(19u64.wrapping_mul(4u64));
																				let t264 = lda_u32(t263, t257);
																				let t265: R<2> = lo(t264);
																				let t266 = t260 - cat_w(t265, Z2);
																				t256 = bsl_w(t257, t266, t256);
																			}
																			if any(&t258) {
																				let t267 = ix_on(t258, t0);
																				let t268 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t267, 352);
																				let t269 = t268 + splat64(18u64.wrapping_mul(4u64));
																				let t270 = lda_u32(t269, t258);
																				let t271 = ceq_r(t270, t27);
																				let mut t272 = Z4;
																				let t273 = t258 & t271;
																				let t274 = t258 & !t271;
																				{
																					let t275 = splat64(0u64);
																					t272 = bsl_w(t273, t275, t272);
																				}
																				if any(&t274) {
																					let t276 = ix_on(t274, t0);
																					let t277 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t276, 352);
																					let t278 = t277 + splat64(20u64.wrapping_mul(4u64));
																					let t279 = lda_u32(t278, t274);
																					let t280 = shr64(x2, 32u64 as u32);
																					let t281: R<2> = lo(t280);
																					let t282 = ceq_r(t279, t281);
																					let mut t283 = Z4;
																					let t284 = t274 & t282;
																					let t285 = t274 & !t282;
																					if any(&t284) {
																						let t286 = ix_on(t284, t0);
																						let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t286, 352);
																						let t288 = ix_on(t284, t0);
																						let t289 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t288, 352);
																						let t290 = t289 + splat64(21u64.wrapping_mul(4u64));
																						let t291 = lda_u32(t290, t284);
																						let t292: R<2> = lo(t291);
																						let t293 = t287 - cat_w(t292, Z2);
																						t283 = bsl_w(t284, t293, t283);
																					}
																					if any(&t285) {
																						let t294 = ix_on(t285, t0);
																						let t295 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t294, 352);
																						let t296 = t295 + splat64(20u64.wrapping_mul(4u64));
																						let t297 = lda_u32(t296, t285);
																						let t298 = ceq_r(t297, t27);
																						let mut t299 = Z4;
																						let t300 = t285 & t298;
																						let t301 = t285 & !t298;
																						{
																							let t302 = splat64(0u64);
																							t299 = bsl_w(t300, t302, t299);
																						}
																						if any(&t301) {
																							let t303 = ix_on(t301, t0);
																							let t304 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t303, 352);
																							let t305 = t304 + splat64(22u64.wrapping_mul(4u64));
																							let t306 = lda_u32(t305, t301);
																							let t307 = shr64(x2, 32u64 as u32);
																							let t308: R<2> = lo(t307);
																							let t309 = ceq_r(t306, t308);
																							let mut t310 = Z4;
																							let t311 = t301 & t309;
																							let t312 = t301 & !t309;
																							if any(&t311) {
																								let t313 = ix_on(t311, t0);
																								let t314 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t313, 352);
																								let t315 = ix_on(t311, t0);
																								let t316 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t315, 352);
																								let t317 = t316 + splat64(23u64.wrapping_mul(4u64));
																								let t318 = lda_u32(t317, t311);
																								let t319: R<2> = lo(t318);
																								let t320 = t314 - cat_w(t319, Z2);
																								t310 = bsl_w(t311, t320, t310);
																							}
																							if any(&t312) {
																								let t321 = ix_on(t312, t0);
																								let t322 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t321, 352);
																								let t323 = t322 + splat64(22u64.wrapping_mul(4u64));
																								let t324 = lda_u32(t323, t312);
																								let t325 = ceq_r(t324, t27);
																								let mut t326 = Z4;
																								let t327 = t312 & t325;
																								let t328 = t312 & !t325;
																								{
																									let t329 = splat64(0u64);
																									t326 = bsl_w(t327, t329, t326);
																								}
																								if any(&t328) {
																									let t330 = ix_on(t328, t0);
																									let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t330, 352);
																									let t332 = t331 + splat64(24u64.wrapping_mul(4u64));
																									let t333 = lda_u32(t332, t328);
																									let t334 = shr64(x2, 32u64 as u32);
																									let t335: R<2> = lo(t334);
																									let t336 = ceq_r(t333, t335);
																									let mut t337 = Z4;
																									let t338 = t328 & t336;
																									let t339 = t328 & !t336;
																									if any(&t338) {
																										let t340 = ix_on(t338, t0);
																										let t341 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t340, 352);
																										let t342 = ix_on(t338, t0);
																										let t343 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t342, 352);
																										let t344 = t343 + splat64(25u64.wrapping_mul(4u64));
																										let t345 = lda_u32(t344, t338);
																										let t346: R<2> = lo(t345);
																										let t347 = t341 - cat_w(t346, Z2);
																										t337 = bsl_w(t338, t347, t337);
																									}
																									if any(&t339) {
																										let t348 = ix_on(t339, t0);
																										let t349 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t348, 352);
																										let t350 = t349 + splat64(24u64.wrapping_mul(4u64));
																										let t351 = lda_u32(t350, t339);
																										let t352 = ceq_r(t351, t27);
																										let mut t353 = Z4;
																										let t354 = t339 & t352;
																										let t355 = t339 & !t352;
																										{
																											let t356 = splat64(0u64);
																											t353 = bsl_w(t354, t356, t353);
																										}
																										if any(&t355) {
																											let t357 = ix_on(t355, t0);
																											let t358 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t357, 352);
																											let t359 = t358 + splat64(26u64.wrapping_mul(4u64));
																											let t360 = lda_u32(t359, t355);
																											let t361 = shr64(x2, 32u64 as u32);
																											let t362: R<2> = lo(t361);
																											let t363 = ceq_r(t360, t362);
																											let mut t364 = Z4;
																											let t365 = t355 & t363;
																											let t366 = t355 & !t363;
																											if any(&t365) {
																												let t367 = ix_on(t365, t0);
																												let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t367, 352);
																												let t369 = ix_on(t365, t0);
																												let t370 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t369, 352);
																												let t371 = t370 + splat64(27u64.wrapping_mul(4u64));
																												let t372 = lda_u32(t371, t365);
																												let t373: R<2> = lo(t372);
																												let t374 = t368 - cat_w(t373, Z2);
																												t364 = bsl_w(t365, t374, t364);
																											}
																											if any(&t366) {
																												let t375 = ix_on(t366, t0);
																												let t376 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t375, 352);
																												let t377 = t376 + splat64(26u64.wrapping_mul(4u64));
																												let t378 = lda_u32(t377, t366);
																												let t379 = ceq_r(t378, t27);
																												let mut t380 = Z4;
																												let t381 = t366 & t379;
																												let t382 = t366 & !t379;
																												{
																													let t383 = splat64(0u64);
																													t380 = bsl_w(t381, t383, t380);
																												}
																												if any(&t382) {
																													let t384 = ix_on(t382, t0);
																													let t385 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t384, 352);
																													let t386 = t385 + splat64(28u64.wrapping_mul(4u64));
																													let t387 = lda_u32(t386, t382);
																													let t388 = shr64(x2, 32u64 as u32);
																													let t389: R<2> = lo(t388);
																													let t390 = ceq_r(t387, t389);
																													let mut t391 = Z4;
																													let t392 = t382 & t390;
																													let t393 = t382 & !t390;
																													if any(&t392) {
																														let t394 = ix_on(t392, t0);
																														let t395 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t394, 352);
																														let t396 = ix_on(t392, t0);
																														let t397 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t396, 352);
																														let t398 = t397 + splat64(29u64.wrapping_mul(4u64));
																														let t399 = lda_u32(t398, t392);
																														let t400: R<2> = lo(t399);
																														let t401 = t395 - cat_w(t400, Z2);
																														t391 = bsl_w(t392, t401, t391);
																													}
																													if any(&t393) {
																														let t402 = ix_on(t393, t0);
																														let t403 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t402, 352);
																														let t404 = t403 + splat64(28u64.wrapping_mul(4u64));
																														let t405 = lda_u32(t404, t393);
																														let t406 = ceq_r(t405, t27);
																														let mut t407 = Z4;
																														let t408 = t393 & t406;
																														let t409 = t393 & !t406;
																														{
																															let t410 = splat64(0u64);
																															t407 = bsl_w(t408, t410, t407);
																														}
																														if any(&t409) {
																															let t411 = ix_on(t409, t0);
																															let t412 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t411, 352);
																															let t413 = t412 + splat64(30u64.wrapping_mul(4u64));
																															let t414 = lda_u32(t413, t409);
																															let t415 = shr64(x2, 32u64 as u32);
																															let t416: R<2> = lo(t415);
																															let t417 = ceq_r(t414, t416);
																															let mut t418 = Z4;
																															let t419 = t409 & t417;
																															let t420 = t409 & !t417;
																															if any(&t419) {
																																let t421 = ix_on(t419, t0);
																																let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t421, 352);
																																let t423 = ix_on(t419, t0);
																																let t424 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t423, 352);
																																let t425 = t424 + splat64(31u64.wrapping_mul(4u64));
																																let t426 = lda_u32(t425, t419);
																																let t427: R<2> = lo(t426);
																																let t428 = t422 - cat_w(t427, Z2);
																																t418 = bsl_w(t419, t428, t418);
																															}
																															if any(&t420) {
																																let t429 = ix_on(t420, t0);
																																let t430 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t429, 352);
																																let t431 = t430 + splat64(30u64.wrapping_mul(4u64));
																																let t432 = lda_u32(t431, t420);
																																let t433 = ceq_r(t432, t27);
																																let mut t434 = Z4;
																																let t435 = t420 & t433;
																																let t436 = t420 & !t433;
																																{
																																	let t437 = splat64(0u64);
																																	t434 = bsl_w(t435, t437, t434);
																																}
																																if any(&t436) {
																																	let t438 = ix_on(t436, t0);
																																	let t439 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t438, 352);
																																	let t440 = t439 + splat64(32u64.wrapping_mul(4u64));
																																	let t441 = lda_u32(t440, t436);
																																	let t442 = shr64(x2, 32u64 as u32);
																																	let t443: R<2> = lo(t442);
																																	let t444 = ceq_r(t441, t443);
																																	let mut t445 = Z4;
																																	let t446 = t436 & t444;
																																	let t447 = t436 & !t444;
																																	if any(&t446) {
																																		let t448 = ix_on(t446, t0);
																																		let t449 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t448, 352);
																																		let t450 = ix_on(t446, t0);
																																		let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t450, 352);
																																		let t452 = t451 + splat64(33u64.wrapping_mul(4u64));
																																		let t453 = lda_u32(t452, t446);
																																		let t454: R<2> = lo(t453);
																																		let t455 = t449 - cat_w(t454, Z2);
																																		t445 = bsl_w(t446, t455, t445);
																																	}
																																	if any(&t447) {
																																		let t456 = ix_on(t447, t0);
																																		let t457 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t456, 352);
																																		let t458 = t457 + splat64(32u64.wrapping_mul(4u64));
																																		let t459 = lda_u32(t458, t447);
																																		let t460 = ceq_r(t459, t27);
																																		let mut t461 = Z4;
																																		let t462 = t447 & t460;
																																		let t463 = t447 & !t460;
																																		{
																																			let t464 = splat64(0u64);
																																			t461 = bsl_w(t462, t464, t461);
																																		}
																																		if any(&t463) {
																																			let t465 = ix_on(t463, t0);
																																			let t466 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t465, 352);
																																			let t467 = t466 + splat64(34u64.wrapping_mul(4u64));
																																			let t468 = lda_u32(t467, t463);
																																			let t469 = shr64(x2, 32u64 as u32);
																																			let t470: R<2> = lo(t469);
																																			let t471 = ceq_r(t468, t470);
																																			let mut t472 = Z4;
																																			let t473 = t463 & t471;
																																			let t474 = t463 & !t471;
																																			if any(&t473) {
																																				let t475 = ix_on(t473, t0);
																																				let t476 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t475, 352);
																																				let t477 = ix_on(t473, t0);
																																				let t478 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t477, 352);
																																				let t479 = t478 + splat64(35u64.wrapping_mul(4u64));
																																				let t480 = lda_u32(t479, t473);
																																				let t481: R<2> = lo(t480);
																																				let t482 = t476 - cat_w(t481, Z2);
																																				t472 = bsl_w(t473, t482, t472);
																																			}
																																			if any(&t474) {
																																				let t483 = ix_on(t474, t0);
																																				let t484 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t483, 352);
																																				let t485 = t484 + splat64(34u64.wrapping_mul(4u64));
																																				let t486 = lda_u32(t485, t474);
																																				let t487 = ceq_r(t486, t27);
																																				let mut t488 = Z4;
																																				let t489 = t474 & t487;
																																				let t490 = t474 & !t487;
																																				{
																																					let t491 = splat64(0u64);
																																					t488 = bsl_w(t489, t491, t488);
																																				}
																																				if any(&t490) {
																																					let t492 = ix_on(t490, t0);
																																					let t493 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t492, 352);
																																					let t494 = t493 + splat64(36u64.wrapping_mul(4u64));
																																					let t495 = lda_u32(t494, t490);
																																					let t496 = shr64(x2, 32u64 as u32);
																																					let t497: R<2> = lo(t496);
																																					let t498 = ceq_r(t495, t497);
																																					let mut t499 = Z4;
																																					let t500 = t490 & t498;
																																					let t501 = t490 & !t498;
																																					if any(&t500) {
																																						let t502 = ix_on(t500, t0);
																																						let t503 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t502, 352);
																																						let t504 = ix_on(t500, t0);
																																						let t505 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t504, 352);
																																						let t506 = t505 + splat64(37u64.wrapping_mul(4u64));
																																						let t507 = lda_u32(t506, t500);
																																						let t508: R<2> = lo(t507);
																																						let t509 = t503 - cat_w(t508, Z2);
																																						t499 = bsl_w(t500, t509, t499);
																																					}
																																					if any(&t501) {
																																						let t510 = ix_on(t501, t0);
																																						let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t510, 352);
																																						let t512 = t511 + splat64(36u64.wrapping_mul(4u64));
																																						let t513 = lda_u32(t512, t501);
																																						let t514 = ceq_r(t513, t27);
																																						let mut t515 = Z4;
																																						let t516 = t501 & t514;
																																						let t517 = t501 & !t514;
																																						{
																																							let t518 = splat64(0u64);
																																							t515 = bsl_w(t516, t518, t515);
																																						}
																																						if any(&t517) {
																																							let t519 = ix_on(t517, t0);
																																							let t520 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t519, 352);
																																							let t521 = t520 + splat64(38u64.wrapping_mul(4u64));
																																							let t522 = lda_u32(t521, t517);
																																							let t523 = shr64(x2, 32u64 as u32);
																																							let t524: R<2> = lo(t523);
																																							let t525 = ceq_r(t522, t524);
																																							let mut t526 = Z4;
																																							let t527 = t517 & t525;
																																							let t528 = t517 & !t525;
																																							if any(&t527) {
																																								let t529 = ix_on(t527, t0);
																																								let t530 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t529, 352);
																																								let t531 = ix_on(t527, t0);
																																								let t532 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t531, 352);
																																								let t533 = t532 + splat64(39u64.wrapping_mul(4u64));
																																								let t534 = lda_u32(t533, t527);
																																								let t535: R<2> = lo(t534);
																																								let t536 = t530 - cat_w(t535, Z2);
																																								t526 = bsl_w(t527, t536, t526);
																																							}
																																							if any(&t528) {
																																								let t537 = ix_on(t528, t0);
																																								let t538 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t537, 352);
																																								let t539 = t538 + splat64(38u64.wrapping_mul(4u64));
																																								let t540 = lda_u32(t539, t528);
																																								let t541 = ceq_r(t540, t27);
																																								let mut t542 = Z4;
																																								let t543 = t528 & t541;
																																								let t544 = t528 & !t541;
																																								{
																																									let t545 = splat64(0u64);
																																									t542 = bsl_w(t543, t545, t542);
																																								}
																																								{
																																									let t546 = splat64(0u64);
																																									t542 = bsl_w(t544, t546, t542);
																																								}
																																								t526 = bsl_w(t528, t542, t526);
																																							}
																																							t515 = bsl_w(t517, t526, t515);
																																						}
																																						t499 = bsl_w(t501, t515, t499);
																																					}
																																					t488 = bsl_w(t490, t499, t488);
																																				}
																																				t472 = bsl_w(t474, t488, t472);
																																			}
																																			t461 = bsl_w(t463, t472, t461);
																																		}
																																		t445 = bsl_w(t447, t461, t445);
																																	}
																																	t434 = bsl_w(t436, t445, t434);
																																}
																																t418 = bsl_w(t420, t434, t418);
																															}
																															t407 = bsl_w(t409, t418, t407);
																														}
																														t391 = bsl_w(t393, t407, t391);
																													}
																													t380 = bsl_w(t382, t391, t380);
																												}
																												t364 = bsl_w(t366, t380, t364);
																											}
																											t353 = bsl_w(t355, t364, t353);
																										}
																										t337 = bsl_w(t339, t353, t337);
																									}
																									t326 = bsl_w(t328, t337, t326);
																								}
																								t310 = bsl_w(t312, t326, t310);
																							}
																							t299 = bsl_w(t301, t310, t299);
																						}
																						t283 = bsl_w(t285, t299, t283);
																					}
																					t272 = bsl_w(t274, t283, t272);
																				}
																				t256 = bsl_w(t258, t272, t256);
																			}
																			t245 = bsl_w(t247, t256, t245);
																		}
																		t229 = bsl_w(t231, t245, t229);
																	}
																	t218 = bsl_w(t220, t229, t218);
																}
																t202 = bsl_w(t204, t218, t202);
															}
															t191 = bsl_w(t193, t202, t191);
														}
														t175 = bsl_w(t177, t191, t175);
													}
													t164 = bsl_w(t166, t175, t164);
												}
												t148 = bsl_w(t150, t164, t148);
											}
											t137 = bsl_w(t139, t148, t137);
										}
										t121 = bsl_w(t123, t137, t121);
									}
									t110 = bsl_w(t112, t121, t110);
								}
								t94 = bsl_w(t96, t110, t94);
							}
							t83 = bsl_w(t85, t94, t83);
						}
						t67 = bsl_w(t69, t83, t67);
					}
					t56 = bsl_w(t58, t67, t56);
				}
				t40 = bsl_w(t42, t56, t40);
			}
			t29 = bsl_w(t31, t40, t29);
		}
		t12 = bsl_w(t14, t29, t12);
	}
	let t547: R<2> = lo(x2);
	let t548: R<2> = lo(t547);
	res = t12 + cat_w(t548, Z2);
	return res;
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i72350347cc867eff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i728f51335d5df68f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i8483f4b2d2507d56(l, lid0, t0, x0b, x0i, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = cge_r(x2, x4_44);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_48);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_52;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `semi_change_header_inner`.
pub(super) unsafe fn i72db9f5769d20c0c(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t12, t13);
			let t14 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t16 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t17 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t21 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t22 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t23 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t24 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t25 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t26 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t27 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t28 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t29 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t30 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t31 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t32 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t36 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t39 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t40 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t41 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t42 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t43 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t44 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t45 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t47.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t48 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t49 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t48, (t49.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `atom_is`.
pub(super) unsafe fn i731e201be16a0735(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = ia6171bf9a68eb3bc(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `fx_own`.
pub(super) unsafe fn i733c711fdad5643c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = splat(a0);
	let t4 = ceq_r(t2, t3);
	let t5 = t1 & t4;
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t6 = bsl_r(t7, t9, t6);
	}
	{
		t6 = bsl_r(t8, t0, t6);
	}
	res = t6;
	return res;
}

/// `delta_runs_shape_of`.
pub(super) unsafe fn i73421e08a0bddd8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `clif_f17_cell`.
pub(super) unsafe fn i734b2ecd51702e34(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) -> R<2> {
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = icc8941f011b8f63a(l, lid0, live, x0, x1, x2, x5);
	x8 = ::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x3), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0.wrapping_add(x4))).0;
	let t1: R<2>;
	if ((x8) != (255u32)) {
		t1 = splat(x8);
	} else {
		let t2: R<2>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 8];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = ib6c209cf5bbf4463(l, lid0, x0, x1, x2, x6, x7);
			t4[j] = t6;
		}
		t2 = regs2(t4);
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i738c6775d4bb70a2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i8cffda97f4a3e5ac(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i8b7c39af073f37c7(l, lid0, live, x0b, x0i, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn i7394c89b070e9d33(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z2; 16];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i669e6dd3775b6495(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
			t4 = t4 & live;
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = t4 & t6;
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z2;
		x6 = t8;
		x7 = id88a9844f81f1ec2(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = idcca6b0b72bcd8dc(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = t9 & t13;
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = Z2;
				let t17 = t14 & t15;
				let t18 = t14 & !t15;
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = x6 - t14;
			}
			let t20 = t9 & live;
			x7 = ie0325941cb01a809(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = live & t22;
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = live & !t24;
				t24 = t24 & live;
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = t24 & t26;
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = i257da85bce2b39b7(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = live & t28;
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = live & !t30;
					t30 = t30 & live;
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = t30 & t32;
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = i257da85bce2b39b7(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = live & t34;
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = live & !t36;
						t36 = t36 & live;
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = t36 & t38;
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i8bb4be77b732d6e6(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = t39 & t40;
						{
							res = bsl_r(t41, x9, res);
							live = live & !t41;
						}
						t39 = t39 & live;
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = t39 & t42;
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = cat_w(lo(x2), Z2);
						let t44 = splat64(0i64 as u64);
						i4e4124b10841d564(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t43, x8, 0i64, t44, t44);
						x10 = i257da85bce2b39b7(l, lid0, live, &mut (*x0), x5, 30u32);
						let t45 = cne_r(x10, t7);
						let t46 = live & t45;
						if any(&t46) {
							let mut t47 = t46;
							loop {
								let t48 = splat((-1i32) as u32);
								x11 = id0638b448bc63188(l, lid0, t47, &mut (*x0), x1b, x1i, x2, t48, x10, &mut (*x3));
								let t49 = cne_r(x11, t7);
								let t50 = t47 & t49;
								{
									res = bsl_r(t50, x11, res);
									live = live & !t50;
								}
								t47 = t47 & live;
								if any(&t47) {
									let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t47 = t47 & t51;
								}
								if !any(&t47) { break; }
							}
						}
						if any(&live) {
							x12 = i257da85bce2b39b7(l, lid0, live, &mut (*x0), x2, 27u32);
							let t52 = ceq_r(x12, t7);
							let t53 = live & t52;
							{
								res = bsl_r(t53, t7, res);
								live = live & !t53;
							}
							if any(&live) {
								let t54 = i669e6dd3775b6495(l, lid0, live, &mut (*x0), x12);
								let t55 = splat(23u32);
								let t56 = cne_r(t54, t55);
								let t57 = live & t56;
								if any(&t57) {
									let mut t58 = t57;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t58, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t59 = splat(8u32);
										res = bsl_r(t58, t59, res);
										live = live & !t58;
										t58 = t58 & live;
										if any(&t58) {
											let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t58 = t58 & t60;
										}
										if !any(&t58) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = id88a9844f81f1ec2(l, lid0, live, &mut (*x0), x12);
									let mut t61 = live;
									loop {
										let t62 = cne_r(x14, t7);
										t61 = t61 & t62;
										if !any(&t61) { break; }
										let mut t63 = Z2;
										let t64 = i1944ca815ed68ed9(l, lid0, t61, &mut (*x0), x14);
										let t65 = !t64;
										let t66 = t61 & t65;
										if any(&t66) {
											t63 = t63 | t66;
										}
										let t67: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t61[r], live[r]), t63[r])));
										if any(&t67) {
											x15 = i669e6dd3775b6495(l, lid0, t67, &mut (*x0), x14);
											let t68 = splat(25u32);
											let t69 = ceq_r(x15, t68);
											let t70 = t67 & t69;
											if any(&t70) {
												let mut t71 = t70;
												loop {
													let t72 = (*x0)[22];
													x16 = iee777ea3e1ae049e(l, lid0, t71, &mut (*x0), x1b, x1i, x2, x13, t72, x14, &mut (*x3));
													let t73 = cne_r(x16, t7);
													let t74 = t71 & t73;
													{
														res = bsl_r(t74, x16, res);
														live = live & !t74;
													}
													t71 = t71 & live;
													if any(&t71) {
														let t75 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t71 = t71 & t75;
													}
													if !any(&t71) { break; }
												}
											}
											let t76 = t67 & !t69;
											if any(&t76) {
												let t77 = splat(26u32);
												let t78 = ceq_r(x15, t77);
												let t79 = t76 & t78;
												if any(&t79) {
													x17 = i257da85bce2b39b7(l, lid0, t79, &mut (*x0), x14, 33u32);
													let t80 = ceq_r(x17, t7);
													let t81 = t79 & t80;
													if any(&t81) {
														let mut t82 = t81;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t82, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t83 = splat(9u32);
															res = bsl_r(t82, t83, res);
															live = live & !t82;
															t82 = t82 & live;
															if any(&t82) {
																let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t82 = t82 & t84;
															}
															if !any(&t82) { break; }
														}
													}
													let t85: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t79[r], live[r]), t63[r])));
													if any(&t85) {
														let t86 = i669e6dd3775b6495(l, lid0, t85, &mut (*x0), x17);
														let t87 = cne_r(t86, t68);
														let t88 = t85 & t87;
														if any(&t88) {
															let mut t89 = t88;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t89, x17, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t90 = splat(10u32);
																res = bsl_r(t89, t90, res);
																live = live & !t89;
																t89 = t89 & live;
																if any(&t89) {
																	let t91 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t89 = t89 & t91;
																}
																if !any(&t89) { break; }
															}
														}
														let t92: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t85[r], live[r]), t63[r])));
														if any(&t92) {
															let mut t93 = t92;
															loop {
																let t94 = (*x0)[23];
																x18 = iee777ea3e1ae049e(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x13, t94, x17, &mut (*x3));
																let t95 = cne_r(x18, t7);
																let t96 = t93 & t95;
																{
																	res = bsl_r(t96, x18, res);
																	live = live & !t96;
																}
																t93 = t93 & live;
																if any(&t93) {
																	let t97 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t93 = t93 & t97;
																}
																if !any(&t93) { break; }
															}
														}
													}
												}
												let t98 = t76 & !t78;
												if any(&t98) {
													let t99 = splat(27u32);
													let t100 = ceq_r(x15, t99);
													let t101 = t98 & t100;
													if any(&t101) {
														x19 = i257da85bce2b39b7(l, lid0, t101, &mut (*x0), x14, 35u32);
														let t102 = ceq_r(x19, t7);
														let t103 = t101 & t102;
														if any(&t103) {
															let mut t104 = t103;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t104, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t105 = splat(11u32);
																res = bsl_r(t104, t105, res);
																live = live & !t104;
																t104 = t104 & live;
																if any(&t104) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t104 = t104 & t106;
																}
																if !any(&t104) { break; }
															}
														}
														let t107: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t101[r], live[r]), t63[r])));
														if any(&t107) {
															let t108 = sx64(x13);
															let t109 = i22cef3328d9f3b3f(l, lid0, t107, &mut (*x0), x19);
															let t110 = cat_w(lo(x2), Z2);
															i4e4124b10841d564(l, lid0, t107, x1b, x1i, 1u32, (*x0)[21], t110, t108, (-1i32) as i64, (*x0)[24], t109);
															x20 = 0u32;
															let mut t111 = t107;
															loop {
																let t112 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t111 = t111 & t112;
																if !any(&t111) { break; }
																let t113: u32;
																if ((x20) == (0u32)) {
																	t113 = 34u32;
																} else {
																	t113 = 36u32;
																}
																x21 = i257da85bce2b39b7(l, lid0, t111, &mut (*x0), x14, t113);
																let t114 = ceq_r(x21, t7);
																let t115 = t111 & t114;
																if any(&t115) {
																	let mut t116 = t115;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t116, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t117 = splat(12u32);
																		res = bsl_r(t116, t117, res);
																		live = live & !t116;
																		t116 = t116 & live;
																		if any(&t116) {
																			let t118 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t116 = t116 & t118;
																		}
																		if !any(&t116) { break; }
																	}
																}
																let t119 = t111 & live;
																if any(&t119) {
																	let t120 = sx64(x13);
																	let t121 = cat_w(lo(x2), Z2);
																	let t122 = splat64((x20 as i64) as u64);
																	let t123 = cat_w(lo(x21), Z2);
																	i4e4124b10841d564(l, lid0, t119, x1b, x1i, 2u32, (*x0)[21], t121, t120, (-1i32) as i64, t122, t123);
																	let mut t124 = t119;
																	loop {
																		x22 = i80efdbf173d65bf1(l, lid0, t124, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t125 = cne_r(x22, t7);
																		let t126 = t124 & t125;
																		{
																			res = bsl_r(t126, x22, res);
																			live = live & !t126;
																		}
																		t124 = t124 & live;
																		if any(&t124) {
																			let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t124 = t124 & t127;
																		}
																		if !any(&t124) { break; }
																	}
																}
																let t128 = t111 & live;
																let t129 = x20;
																x20 = x20.wrapping_add(1u32);
																t111 = t111 & live;
															}
														}
													}
													let t130 = t98 & !t100;
													if any(&t130) {
														let mut t131 = t130;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t131, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t132 = splat(13u32);
															res = bsl_r(t131, t132, res);
															live = live & !t131;
															t131 = t131 & live;
															if any(&t131) {
																let t133 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t131 = t131 & t133;
															}
															if !any(&t131) { break; }
														}
													}
												}
											}
											let t134: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t67[r], live[r]), t63[r])));
											if any(&t134) {
												let t135 = x13;
												x13 = x13 - t134;
											}
										}
										let t136 = t61 & live;
										let t137 = ie0325941cb01a809(l, lid0, t136, &mut (*x0), x12, x14);
										x14 = bsl_r(t136, t137, x14);
										t61 = t61 & live;
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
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

/// `wave_head_claim_items_inner`.
pub(super) unsafe fn i73bd028712b23a51(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = iac6d425001a84325(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iac6d425001a84325(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i73dce52077d13813(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `own_of`.
pub(super) unsafe fn i7404ff47149b96ed(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 240]; 8] {
	let mut x2 = [[0u8; 240]; 8];
	let mut live = k;
	let mut res: [[u8; 240]; 8] = [[0u8; 240]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 240));
	let t3 = id485d043f084d5f2(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words2(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 240));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 240));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(204u64 as usize) as *const u8, t9, 208);
	let t11 = ia57580007c500a69(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words2(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 240));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t15, 208);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
	let t22 = words2(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 240));
	let t23 = words2(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(240)) as *mut u8, 208); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(240)) as *const [u8; 240]).read_unaligned(); } }
	return res;
}

/// `phase_digests`.
pub(super) unsafe fn i740a0de96c8261b9(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, shared_x6: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x11] = [Z2; 2];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	x7 = i64061235876550ca(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t1 = iota(x10);
		let t2 = clt_r(t1, x7);
		let t3 = iota(x4.wrapping_add(x9));
		let t4 = splat(64u32);
		let t5 = clt_r(t3, t4);
		x11 = t5 & t2;
		x12 = t0;
		if any(&x11) {
			let t6 = iota(x1i);
			let t7 = ix_on(x11, t6);
			let t8 = ld_u64(x1b as *const u8, t7, 64);
			let t9 = ix_on(x11, t6);
			let t10 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t9, 64);
			let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t12 = t10 + t11;
			let t13: R<2> = lo(t12);
			let t14 = t8 + cat_w(t13, Z2);
			let t15 = lda_u32(t14, x11);
			let t16 = ic6c1da34b38c359b(l, lid0, x11, x0b, x0i, t15);
			x12 = bsl_w(x11, t16, x12);
			let t17 = ix_on(x11, t6);
			let t18 = ld_u64(x1b as *const u8, t17, 64);
			let t19 = ix_on(x11, t6);
			let t20 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t19, 64);
			let t21: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t22 = t20 + t21;
			let t23: R<2> = lo(t22);
			let t24 = t18 + cat_w(t23, Z2);
			let t25 = lda_u32(t24, x11);
			let t26 = splat(1u32);
			let t27 = ceq_r(t25, t26);
			let mut t28 = Z4;
			let t29 = x11 & t27;
			let t30 = x11 & !t27;
			{
				t28 = bsl_w(t29, x12, t28);
			}
			{
				let t31 = splat64(0u64) - x12;
				t28 = bsl_w(t30, t31, t28);
			}
			x12 = bsl_w(x11, t28, x12);
		}
		let t32 = i282114e94b31638c(l, lid0, x12, x4, x5, shared_x6);
		let t33 = iota(0u32);
		x13_0 = ld_u64((t32.as_ptr() as *const u8) as *const u8, t33, 16);
		x13_8 = ld_u64((t32.as_ptr() as *const u8).wrapping_add(8) as *const u8, t33, 16);
		if any(&x11) {
			let t34 = x8 + x13_0;
			let t35 = iota(x2i);
			let t36 = ix_on(x11, t35);
			let t37 = ld_u64(x2b as *const u8, t36, 104);
			let t38 = ix_on(x11, t35);
			let t39 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t38, 104);
			let t40: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t41 = t39 + t40;
			let t42: R<2> = lo(t41);
			let t43 = t37 + cat_w(t42, Z2);
			sta_u64(t43, x11, t34);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t44 = iota(x4);
		let t45 = Z2;
		let t46 = ceq_r(t44, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = iota(x2i);
			let t49 = ix_on(t47, t48);
			let t50 = ld_u64(x2b as *const u8, t49, 104);
			let t51 = ix_on(t47, t48);
			let t52 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t51, 104);
			let t53 = splat(8u32.wrapping_mul(x3));
			let t54 = t52 + t53;
			let t55: R<2> = lo(t54);
			let t56 = t50 + cat_w(t55, Z2);
			sta_u64(t56, t47, x8);
		}
	}
}

/// `enc_resid`.
pub(super) unsafe fn i7439d479df6ec902(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<4>) -> [[u8; 16]; 8] {
	let [mut x4_0, mut x5_0, mut x6_0, mut x4_8, mut x5_8, mut x6_8] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = i0caa3a6fe68377b0(l, lid0, live, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x4_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 16);
	let t3 = ix_on(live, t1);
	x4_8 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t3, 16);
	let t4 = i6082c45c93b382d6(l, lid0, live, x2, x3);
	let t5 = ix_on(live, t1);
	x5_0 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t5, 16);
	let t6 = ix_on(live, t1);
	x5_8 = ld_u64((t4.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 16);
	x6_0 = x4_0 + x5_0;
	let t7 = x4_8 + x5_8;
	let t8 = lt64(x6_0, x4_0);
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = Z2;
		t9 = bsl_r(t11, t13, t9);
	}
	let t14: R<2> = lo(t9);
	x6_8 = t7 + cat_w(t14, Z2);
	let t15 = i0caa3a6fe68377b0(l, lid0, live, x0);
	let mut t16 = [[0u8; 16]; 8];
	let t17 = words4(x6_0);
	let t18 = words4(x6_8);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t17[8 + j] as u64) << 32 | t17[j] as u64); (t16[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64); }
	let t19 = i7e40a0e4af61aa62(l, lid0, live, t15.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32);
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_map_holds`.
pub(super) unsafe fn i74badd7a46878bd3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: *const u8, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(8u32);
		let t9 = t8 * x7;
		let t10 = t9 + t5;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = splat(448u32);
		let t14 = t13 + t12;
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<2>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23 = t8 * x7;
		let t24 = t23 + t2;
		let t25 = t11 * t24;
		let t26 = t13 + t25;
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30 = clt_r(t29, x6);
			t28 = t28 & t30;
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i2ba5fd86a8cd499b(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t34 = ne64(t32, (*x5)[t33]);
			let t35 = t28 & t34;
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			let t37 = t28 & live;
			let t38 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = t28 & live;
		}
		let t39 = t7 & live;
		if any(&t39) {
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t39, t40, res);
			live = live & !t39;
		}
	}
	if any(&live) {
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x3);
			let mut t44 = [0u32; 16];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, x2, t43[j]);
				let t47: u64 = t46 as usize as u64;
				t44[j] = t47 as u32;
				t44[8 + j] = (t47 >> 32) as u32;
			}
			t41 = regs4(t44);
		} else {
			t41 = i74c98d6871be6a1d(l, lid0, live, x0, x2, x3);
		}
		x12 = t41;
		let t48 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x13);
			let t51 = clt_r(t50, x6);
			t49 = t49 & t51;
			if !any(&t49) { break; }
			let t52: R<4>;
			let t53 = bits(&t49);
			if t53.count_ones() <= 2 {
				let t54 = words4(x12);
				let t55 = words2(x7);
				let mut t56 = [0u32; 16];
				let mut t57 = t53;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x13);
					let t59: u64 = t58 as u64;
					t56[j] = t59 as u32;
					t56[8 + j] = (t59 >> 32) as u32;
				}
				t52 = regs4(t56);
			} else {
				let t60 = splat(x13);
				t52 = i1c5ec8f209decd30(l, lid0, t49, x12, x7, t60);
			}
			let t61 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t62 = ne64(t52, (*x5)[t61]);
			let t63 = t49 & t62;
			{
				let t64 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t63, t64, res);
				live = live & !t63;
			}
			let t65 = t49 & live;
			let t66 = x13;
			x13 = x13.wrapping_add(1u32);
			t49 = t49 & live;
		}
		if any(&live) {
			let t67 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t67, res);
			live = live & !live;
		}
	}
	res
}

/// `fx_runs`.
pub(super) unsafe fn i74c98d6871be6a1d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1 = t0 + x2;
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z2;
	let t5 = words2(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i81357dfff88ca4fe(l, lid0, live, x0, t4);
	return res;
}

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `semi_key`.
pub(super) unsafe fn i74e13052b4ccdd55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = i5de406471fb348be(l, lid0, live, x0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i5de406471fb348be(l, lid0, live, x0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `wv_end_rel`.
pub(super) unsafe fn i76649c5a99dbdd2d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = ic9e63fa5ddec24e2(l, lid0, live, x0, x5);
	let t2: R<2>;
	if ((t1) == (0u32)) {
		t2 = splat(4294967295u32);
	} else {
		let t3 = ice037572c33bfb1c(l, lid0, live, x0, x5, x4);
		let t4 = i363b06b5ed58c25c(l, lid0, live, x0, t3);
		t2 = i2b9699e1792e407b(l, lid0, live, x1, t4);
	}
	res = t2;
	return res;
}

/// `ukl_blocks`.
pub(super) unsafe fn i7691027acab70083(l: &Launch, lid0: u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) -> [u8; 168] {
	let mut x21 = [0u8; 168];
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	((x21.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned((blk0 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned((blk1 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned((blk2 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned((blk3 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned((blk4 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut *const u8).write_unaligned((blk5 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut *const u8).write_unaligned((blk6 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut *const u8).write_unaligned((blk7 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut *const u8).write_unaligned((blk8 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned((blk9 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut *const u8).write_unaligned((blk10 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut *const u8).write_unaligned((blk11 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut *const u8).write_unaligned((blk12 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut *const u8).write_unaligned((blk13 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut *const u8).write_unaligned((blk14 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut *const u8).write_unaligned((blk15 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut *const u8).write_unaligned((blk16 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut *const u8).write_unaligned((blk17 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut *const u8).write_unaligned((blk18 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut *const u8).write_unaligned((blk19 as *const u8));
	((x21.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut *const u8).write_unaligned((blkd as *const u8));
	res = ((x21.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn i76f034199117eda3(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i0cdc84dbbd6b87f8(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i0cdc84dbbd6b87f8(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `ix_entry`.
#[inline]
pub(super) unsafe fn i7742afe5b101574c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `consolidate_encplan_items_inner`.
pub(super) unsafe fn i778d24830cf822e7(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i51b13f89348c486d(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i51b13f89348c486d(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `wv_held_at`.
pub(super) unsafe fn i77907ba19d2a0faa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11 = [[0u8; 352]; 8];
	let mut x14: u32 = 0;
	let [mut x10, mut x12, mut x13] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = icbe997ebadc373c4(l, lid0, live, t0, x8);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x9, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, t1, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = i98c97be9e2613045(l, lid0, live, x0, x9);
		let t5 = words2(live);
		for j in 0..8 { if t5[j] != 0 { core::ptr::copy(((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
		let t6 = splat(2u32);
		let t7 = clt_r(x10, t6);
		let mut t8 = Z2;
		let t9 = live & t7;
		let t10 = live & !t7;
		{
			t8 = bsl_r(t9, x10, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = iota(0u32);
		let t12 = words2(t11);
		stj_u32(live, t8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t12[j] as usize * 352));
		let t13 = splat64(1u64.wrapping_shl(4u64 as u32));
		let t14 = words2(t11);
		stj_u64(live, t13, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t14[j] as usize * 352));
		let t15 = Z2;
		let t16 = cgt_r(x10, t15);
		let t17 = live & t16;
		if any(&t17) {
			let t18 = iota(x7);
			let t19 = i0961616a02e150d0(l, lid0, t17, x0, x1, x2, x3, x4, x5, x6, t18, x8, 0u32);
			let t20 = words2(t11);
			stj_u64(t17, t19, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t20[j] as usize * 352));
		}
		let t21 = splat(1u32);
		let t22 = cgt_r(x10, t21);
		let t23 = live & t22;
		if any(&t23) {
			let t24 = iota(x7);
			let t25 = i0961616a02e150d0(l, lid0, t23, x0, x1, x2, x3, x4, x5, x6, t24, x8, 1u32);
			let t26 = words2(t11);
			stj_u64(t23, t25, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(272u64 as usize) as *mut u8).add(t26[j] as usize * 352));
		}
		x12 = i19f7e5894b078bf6(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
		let mut t27 = live;
		loop {
			let t28 = cne_r(x12, t1);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			x13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x14 = 2u32;
			let mut t29 = t27;
			loop {
				let t30 = splat(x14);
				let t31 = clt_r(t30, x10);
				let t32 = t31 & x13;
				t29 = t29 & t32;
				if !any(&t29) { break; }
				let t33 = splat(x14);
				let t34 = i2b13f9cbe198b186(l, lid0, t29, x0, x9, x12, t33);
				let t35 = iota(x7);
				let t36 = i0961616a02e150d0(l, lid0, t29, x0, x1, x2, x3, x4, x5, x6, t35, x8, x14);
				let t37 = eq64(t34, t36);
				x13 = bsl_r(t29, t37, x13);
				let t38 = t29 & live;
				let t39 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t40 = t27 & x13;
			{
				res = bsl_r(t40, x12, res);
				live = live & !t40;
			}
			let t41 = t27 & live;
			x12 = i19f7e5894b078bf6(l, lid0, t41, x11.as_mut_ptr() as *const u8, 0u32);
			t27 = t27 & live;
		}
		if any(&live) {
			res = bsl_r(live, t1, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_place`.
pub(super) unsafe fn i77a37cc8c881b22a(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u64) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 80u32, 8u32);
	x4 = i0770a6795668aa05(l, lid0, splat(u32::MAX), x0, 48u32);
	x5 = (x2 as u32) & x4;
	loop {
		if !(((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
		x5 = x5.wrapping_add(1u32) & x4;
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2.wrapping_shr(32u64 as u32) as u32);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u32).write_unaligned(x1.wrapping_add(1u32));
}

/// `fx_wants`.
pub(super) unsafe fn i77bf2ce460d4341b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 256);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t7, 256);
		let t9 = splat(1u32);
		let t10 = ceq_r(t8, t9);
		let t11 = live & t10;
		if any(&t11) {
			let t12 = !x2;
			let t13 = ix_on(t11, t0);
			let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 256);
			let t15 = cne_r(t14, t9);
			let t16 = t12 | t15;
			let t17 = splat(0i32 as u32);
			let t18: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x1[r]), vreinterpretq_s32_u32(t17[r]))));
			let t19 = t16 | t18;
			res = bsl_r(t11, t19, res);
			live = live & !t11;
		}
		if any(&live) {
			let t20 = ix_on(live, t0);
			let t21 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t20, 256);
			let t22 = splat(2u32);
			let t23 = ceq_r(t21, t22);
			let t24 = x2 & t23;
			let t25 = splat(0i32 as u32);
			let t26: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x1[r]), vreinterpretq_s32_u32(t25[r]))));
			let t27 = t24 & t26;
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

/// `umax`.
#[inline]
pub(super) unsafe fn i77d0fa05e70b412e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

