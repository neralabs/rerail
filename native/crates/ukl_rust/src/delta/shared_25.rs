//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `blk`.
pub(super) unsafe fn i854721e69febe48f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 472);
	let t3 = ic13d6738071b550a(l, lid0, live, t2, x1);
	let t4 = t3 + splat64(16u64);
	x2 = lda_u64(t4, live);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t5, 472);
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
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 472);
		let t17 = ix_on(t13, t0);
		let t18 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t17, 472);
		let t19 = t18 + splat64(1u64.wrapping_mul(4u64));
		let t20 = lda_u32(t19, t13);
		let t21: R<2> = lo(t20);
		let t22 = t16 - cat_w(t21, Z2);
		t12 = bsl_w(t13, t22, t12);
	}
	if any(&t14) {
		let t23 = ix_on(t14, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t23, 472);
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
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t33, 472);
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
				let t44 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t43, 472);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t45, 472);
				let t47 = t46 + splat64(3u64.wrapping_mul(4u64));
				let t48 = lda_u32(t47, t41);
				let t49: R<2> = lo(t48);
				let t50 = t44 - cat_w(t49, Z2);
				t40 = bsl_w(t41, t50, t40);
			}
			if any(&t42) {
				let t51 = ix_on(t42, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t51, 472);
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
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t60, 472);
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
						let t71 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t70, 472);
						let t72 = ix_on(t68, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t72, 472);
						let t74 = t73 + splat64(5u64.wrapping_mul(4u64));
						let t75 = lda_u32(t74, t68);
						let t76: R<2> = lo(t75);
						let t77 = t71 - cat_w(t76, Z2);
						t67 = bsl_w(t68, t77, t67);
					}
					if any(&t69) {
						let t78 = ix_on(t69, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t78, 472);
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
							let t88 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t87, 472);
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
								let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t97, 472);
								let t99 = ix_on(t95, t0);
								let t100 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t99, 472);
								let t101 = t100 + splat64(7u64.wrapping_mul(4u64));
								let t102 = lda_u32(t101, t95);
								let t103: R<2> = lo(t102);
								let t104 = t98 - cat_w(t103, Z2);
								t94 = bsl_w(t95, t104, t94);
							}
							if any(&t96) {
								let t105 = ix_on(t96, t0);
								let t106 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t105, 472);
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
									let t115 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t114, 472);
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
										let t125 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 472);
										let t126 = ix_on(t122, t0);
										let t127 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t126, 472);
										let t128 = t127 + splat64(9u64.wrapping_mul(4u64));
										let t129 = lda_u32(t128, t122);
										let t130: R<2> = lo(t129);
										let t131 = t125 - cat_w(t130, Z2);
										t121 = bsl_w(t122, t131, t121);
									}
									if any(&t123) {
										let t132 = ix_on(t123, t0);
										let t133 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t132, 472);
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
											let t142 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t141, 472);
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
												let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t151, 472);
												let t153 = ix_on(t149, t0);
												let t154 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t153, 472);
												let t155 = t154 + splat64(11u64.wrapping_mul(4u64));
												let t156 = lda_u32(t155, t149);
												let t157: R<2> = lo(t156);
												let t158 = t152 - cat_w(t157, Z2);
												t148 = bsl_w(t149, t158, t148);
											}
											if any(&t150) {
												let t159 = ix_on(t150, t0);
												let t160 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t159, 472);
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
													let t169 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t168, 472);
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
														let t179 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t178, 472);
														let t180 = ix_on(t176, t0);
														let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t180, 472);
														let t182 = t181 + splat64(13u64.wrapping_mul(4u64));
														let t183 = lda_u32(t182, t176);
														let t184: R<2> = lo(t183);
														let t185 = t179 - cat_w(t184, Z2);
														t175 = bsl_w(t176, t185, t175);
													}
													if any(&t177) {
														let t186 = ix_on(t177, t0);
														let t187 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t186, 472);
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
															let t196 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t195, 472);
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
																let t206 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t205, 472);
																let t207 = ix_on(t203, t0);
																let t208 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t207, 472);
																let t209 = t208 + splat64(15u64.wrapping_mul(4u64));
																let t210 = lda_u32(t209, t203);
																let t211: R<2> = lo(t210);
																let t212 = t206 - cat_w(t211, Z2);
																t202 = bsl_w(t203, t212, t202);
															}
															if any(&t204) {
																let t213 = ix_on(t204, t0);
																let t214 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t213, 472);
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
																	let t223 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t222, 472);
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
																		let t233 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t232, 472);
																		let t234 = ix_on(t230, t0);
																		let t235 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t234, 472);
																		let t236 = t235 + splat64(17u64.wrapping_mul(4u64));
																		let t237 = lda_u32(t236, t230);
																		let t238: R<2> = lo(t237);
																		let t239 = t233 - cat_w(t238, Z2);
																		t229 = bsl_w(t230, t239, t229);
																	}
																	if any(&t231) {
																		let t240 = ix_on(t231, t0);
																		let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t240, 472);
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
																			let t250 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t249, 472);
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
																				let t260 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t259, 472);
																				let t261 = ix_on(t257, t0);
																				let t262 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t261, 472);
																				let t263 = t262 + splat64(19u64.wrapping_mul(4u64));
																				let t264 = lda_u32(t263, t257);
																				let t265: R<2> = lo(t264);
																				let t266 = t260 - cat_w(t265, Z2);
																				t256 = bsl_w(t257, t266, t256);
																			}
																			if any(&t258) {
																				let t267 = ix_on(t258, t0);
																				let t268 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t267, 472);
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
																					let t277 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t276, 472);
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
																						let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t286, 472);
																						let t288 = ix_on(t284, t0);
																						let t289 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t288, 472);
																						let t290 = t289 + splat64(21u64.wrapping_mul(4u64));
																						let t291 = lda_u32(t290, t284);
																						let t292: R<2> = lo(t291);
																						let t293 = t287 - cat_w(t292, Z2);
																						t283 = bsl_w(t284, t293, t283);
																					}
																					if any(&t285) {
																						let t294 = ix_on(t285, t0);
																						let t295 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t294, 472);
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
																							let t304 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t303, 472);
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
																								let t314 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t313, 472);
																								let t315 = ix_on(t311, t0);
																								let t316 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t315, 472);
																								let t317 = t316 + splat64(23u64.wrapping_mul(4u64));
																								let t318 = lda_u32(t317, t311);
																								let t319: R<2> = lo(t318);
																								let t320 = t314 - cat_w(t319, Z2);
																								t310 = bsl_w(t311, t320, t310);
																							}
																							if any(&t312) {
																								let t321 = ix_on(t312, t0);
																								let t322 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t321, 472);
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
																									let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t330, 472);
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
																										let t341 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t340, 472);
																										let t342 = ix_on(t338, t0);
																										let t343 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t342, 472);
																										let t344 = t343 + splat64(25u64.wrapping_mul(4u64));
																										let t345 = lda_u32(t344, t338);
																										let t346: R<2> = lo(t345);
																										let t347 = t341 - cat_w(t346, Z2);
																										t337 = bsl_w(t338, t347, t337);
																									}
																									if any(&t339) {
																										let t348 = ix_on(t339, t0);
																										let t349 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t348, 472);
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
																											let t358 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t357, 472);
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
																												let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t367, 472);
																												let t369 = ix_on(t365, t0);
																												let t370 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t369, 472);
																												let t371 = t370 + splat64(27u64.wrapping_mul(4u64));
																												let t372 = lda_u32(t371, t365);
																												let t373: R<2> = lo(t372);
																												let t374 = t368 - cat_w(t373, Z2);
																												t364 = bsl_w(t365, t374, t364);
																											}
																											if any(&t366) {
																												let t375 = ix_on(t366, t0);
																												let t376 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t375, 472);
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
																													let t385 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t384, 472);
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
																														let t395 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t394, 472);
																														let t396 = ix_on(t392, t0);
																														let t397 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t396, 472);
																														let t398 = t397 + splat64(29u64.wrapping_mul(4u64));
																														let t399 = lda_u32(t398, t392);
																														let t400: R<2> = lo(t399);
																														let t401 = t395 - cat_w(t400, Z2);
																														t391 = bsl_w(t392, t401, t391);
																													}
																													if any(&t393) {
																														let t402 = ix_on(t393, t0);
																														let t403 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t402, 472);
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
																															let t412 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t411, 472);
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
																																let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t421, 472);
																																let t423 = ix_on(t419, t0);
																																let t424 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t423, 472);
																																let t425 = t424 + splat64(31u64.wrapping_mul(4u64));
																																let t426 = lda_u32(t425, t419);
																																let t427: R<2> = lo(t426);
																																let t428 = t422 - cat_w(t427, Z2);
																																t418 = bsl_w(t419, t428, t418);
																															}
																															if any(&t420) {
																																let t429 = ix_on(t420, t0);
																																let t430 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t429, 472);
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
																																	let t439 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t438, 472);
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
																																		let t449 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t448, 472);
																																		let t450 = ix_on(t446, t0);
																																		let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t450, 472);
																																		let t452 = t451 + splat64(33u64.wrapping_mul(4u64));
																																		let t453 = lda_u32(t452, t446);
																																		let t454: R<2> = lo(t453);
																																		let t455 = t449 - cat_w(t454, Z2);
																																		t445 = bsl_w(t446, t455, t445);
																																	}
																																	if any(&t447) {
																																		let t456 = ix_on(t447, t0);
																																		let t457 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t456, 472);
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
																																			let t466 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t465, 472);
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
																																				let t476 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t475, 472);
																																				let t477 = ix_on(t473, t0);
																																				let t478 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t477, 472);
																																				let t479 = t478 + splat64(35u64.wrapping_mul(4u64));
																																				let t480 = lda_u32(t479, t473);
																																				let t481: R<2> = lo(t480);
																																				let t482 = t476 - cat_w(t481, Z2);
																																				t472 = bsl_w(t473, t482, t472);
																																			}
																																			if any(&t474) {
																																				let t483 = ix_on(t474, t0);
																																				let t484 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t483, 472);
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
																																					let t493 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t492, 472);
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
																																						let t503 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t502, 472);
																																						let t504 = ix_on(t500, t0);
																																						let t505 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t504, 472);
																																						let t506 = t505 + splat64(37u64.wrapping_mul(4u64));
																																						let t507 = lda_u32(t506, t500);
																																						let t508: R<2> = lo(t507);
																																						let t509 = t503 - cat_w(t508, Z2);
																																						t499 = bsl_w(t500, t509, t499);
																																					}
																																					if any(&t501) {
																																						let t510 = ix_on(t501, t0);
																																						let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t510, 472);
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
																																							let t520 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t519, 472);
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
																																								let t530 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t529, 472);
																																								let t531 = ix_on(t527, t0);
																																								let t532 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t531, 472);
																																								let t533 = t532 + splat64(39u64.wrapping_mul(4u64));
																																								let t534 = lda_u32(t533, t527);
																																								let t535: R<2> = lo(t534);
																																								let t536 = t530 - cat_w(t535, Z2);
																																								t526 = bsl_w(t527, t536, t526);
																																							}
																																							if any(&t528) {
																																								let t537 = ix_on(t528, t0);
																																								let t538 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t537, 472);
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

/// `consolidate_place_inner`.
pub(super) unsafe fn i855655d0f80ca9a5(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i8b7ca0d1cd88d51d(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t20 = ia57580007c500a69(l, lid0, splat(u32::MAX), t17, t19);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i551df6da1ca48b5c(l, lid0, t16.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, x39, x35, x30, x31, shared);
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

/// `replace_rows_header_inner`.
pub(super) unsafe fn i85cc01e1f5b4b7b6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14: *const u8 = t13.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			i45fa684c90fd0cc6(l, lid0, live, t12, t14);
			let t15 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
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

/// `text_same`.
pub(super) unsafe fn i862490146e0c318f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i84e508317d5a7390(l, lid0, live, x0b, x0i);
	let t1 = i84e508317d5a7390(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t9 = ie89ec2652a5774db(l, lid0, splat(u32::MAX), t8);
				t6[j] = t9 as u32;
			}
			t4 = regs2(t6);
		} else {
			t4 = i11b8325c5fb3d92e(l, lid0, t2, t0.as_ptr() as *const u8, 0u32);
		}
		x4 = t4;
		let t10: R<2>;
		let t11 = bits(&t2);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14: *const u8 = ((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t15 = ie89ec2652a5774db(l, lid0, splat(u32::MAX), t14);
				t12[j] = t15 as u32;
			}
			t10 = regs2(t12);
		} else {
			t10 = i11b8325c5fb3d92e(l, lid0, t2, t1.as_ptr() as *const u8, 0u32);
		}
		x5 = t10;
		let t16 = cne_r(x4, x5);
		let t17 = t2 & t16;
		{
			let t18 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t17, t18, res);
			live = live & !t17;
		}
		let t19 = t2 & live;
		if any(&t19) {
			let t20 = splat(0i32 as u32);
			let t21: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t20[r]))));
			let t22 = t19 & t21;
			{
				let t23 = splat((-1i32) as u32);
				let t24 = ceq_r(x4, t23);
				res = bsl_r(t22, t24, res);
				live = live & !t22;
			}
		}
		let t25 = t2 & live;
		t2 = t2 & live;
	}
	res
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i864320281444e15c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i95b8bc0496d49530(l, lid0, live, x0, x1, x2, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x3) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `probe_open`.
pub(super) unsafe fn i8643f60698574366(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i076c821ac94dc379(l, lid0, live, x0b, x0i, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(184u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 80); } }
	let t2 = iota(x0i);
	let t3 = words2(t2);
	stj_u32(live, x1, |j| (x0b.wrapping_add(308u64 as usize) as *mut u8).add(t3[j] as usize * 352));
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t5, 80);
	let t7 = words2(t2);
	stj_u32(live, t6, |j| (x0b.wrapping_add(312u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	let t8 = ix_on(live, t4);
	let t9 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t8, 80);
	let t10 = words2(t2);
	stj_u32(live, t9, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t10[j] as usize * 352));
	let t11 = ix_on(live, t4);
	let t12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
	let t13 = words2(t2);
	stj_u32(live, t12, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t13[j] as usize * 352));
	let t14 = splat(2u32);
	let t15 = words2(t2);
	stj_u32(live, t14, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t15[j] as usize * 352));
	let t16 = ix_on(live, t4);
	let t17 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t16, 80);
	let t18 = ix_on(live, t4);
	let t19 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t18, 80);
	let t20 = ceq_r(t17, t19);
	let t21 = ix_on(live, t2);
	let t22 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t21, 352);
	let t23 = Z2;
	let t24 = ceq_r(t22, t23);
	let t25 = t20 | t24;
	let t26 = live & t25;
	{
		live = live & !t26;
	}
	if any(&live) {
		let t27 = ix_on(live, t4);
		let t28 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t27, 80);
		let t29 = tst_r(t28, t28);
		let t30 = live & t29;
		if any(&t30) {
			let t31: R<2>;
			let t32 = bits(&t30);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 8];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
					t33[j] = t35;
				}
				t31 = regs2(t33);
			} else {
				let t36: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
				let t37: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
				let t38 = cat_w(lo(t36), lo(t37));
				let t39 = splat64(x0b as usize as u64) + t38;
				let t40 = cat_w(lo(t39), hi(t39));
				t31 = i1f7911cc5fc8b50a(l, lid0, t30, t40, t23);
			}
			let t41 = splat(16u32);
			let t42 = clt_r(t31, t41);
			let mut t43 = Z4;
			let t44 = t30 & t42;
			let t45 = t30 & !t42;
			if any(&t44) {
				let t46 = ix_on(t44, t4);
				let t47 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t46, 80);
				let t48: R<2>;
				let t49 = bits(&t44);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
						t50[j] = t52;
					}
					t48 = regs2(t50);
				} else {
					let t53: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
					let t54: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
					let t55 = cat_w(lo(t53), lo(t54));
					let t56 = splat64(x0b as usize as u64) + t55;
					let t57 = cat_w(lo(t56), hi(t56));
					t48 = i1f7911cc5fc8b50a(l, lid0, t44, t57, t23);
				}
				let t58 = splat(8u32);
				let t59 = t58 * t48;
				let t60 = splat(648u32);
				let t61 = t60 + t59;
				let t62: R<2> = lo(t61);
				let t63 = t47 + cat_w(t62, Z2);
				let t64 = lda_u64(t63, t44);
				t43 = bsl_w(t44, t64, t43);
			}
			{
				let t65 = splat64(0u64);
				t43 = bsl_w(t45, t65, t43);
			}
			x3 = t43;
			let t66 = eq64(x3, splat64(0u64));
			let t67 = t30 & t66;
			{
				live = live & !t67;
			}
			let t68 = t30 & live;
			if any(&t68) {
				let t69 = ix_on(t68, t4);
				let t70 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t69, 80);
				let t71 = t70 + splat64(632u64);
				x4 = lda_u32(t71, t68);
				let t72 = splat(3u32);
				let t73 = words2(t2);
				stj_u32(t68, t72, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t73[j] as usize * 352));
				let t74: R<4>;
				let t75 = bits(&t68);
				if t75.count_ones() <= 2 {
					let t76 = words4(x3);
					let t77 = words2(x4);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t76[8 + j] as u64) << 32 | t76[j] as u64, t77[j]);
						let t81: u64 = t80;
						t78[j] = t81 as u32;
						t78[8 + j] = (t81 >> 32) as u32;
					}
					t74 = regs4(t78);
				} else {
					t74 = ib9319917d47ffa77(l, lid0, t68, x3, x4);
				}
				let t82 = words2(t2);
				stj_u64(t68, t74, |j| (x0b.wrapping_add(344u64 as usize) as *mut u8).add(t82[j] as usize * 352));
				let t83 = ix_on(t68, t4);
				let t84 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t83, 80);
				let t85: R<4>;
				let t86 = bits(&t68);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 16];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
						let t90: u64 = t89 as u64;
						t87[j] = t90 as u32;
						t87[8 + j] = (t90 >> 32) as u32;
					}
					t85 = regs4(t87);
				} else {
					let t91: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
					let t92: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
					let t93 = cat_w(lo(t91), lo(t92));
					let t94 = splat64(x0b as usize as u64) + t93;
					let t95 = cat_w(lo(t94), hi(t94));
					t85 = if5b4bcc41cd9f87d(l, lid0, t68, t95, 0u32);
				}
				let t96: R<2>;
				let t97 = bits(&t68);
				if t97.count_ones() <= 2 {
					let t98 = words4(t85);
					let t99 = words2(x4);
					let mut t100 = [0u32; 8];
					let mut t101 = t97;
					while t101 != 0 {
						let j = t101.trailing_zeros() as usize;
						t101 &= t101 - 1;
						let t102 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64, t99[j]);
						t100[j] = t102;
					}
					t96 = regs2(t100);
				} else {
					t96 = i6d69a71eb8b38c81(l, lid0, t68, t85, x4);
				}
				let t103 = splat(4u32);
				let t104 = t103 * t96;
				let t105: R<2> = lo(t104);
				let t106 = x3 + cat_w(t105, Z2);
				let t107 = t84 + t106;
				let t108 = lda_u32(t107, t68);
				let t109 = words2(t2);
				stj_u32(t68, t108, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t109[j] as usize * 352));
				let t110 = words2(t2);
				stj_u32(t68, t23, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t110[j] as usize * 352));
				live = live & !t68;
			}
		}
		if any(&live) {
			let t111 = i7b0880ef4082aeb4(l, lid0, live, x0b, x0i, x1);
			let t112 = !t111;
			let t113 = live & t112;
			if any(&t113) {
				let t114 = ix_on(t113, t2);
				let t115 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t114, 352);
				let t116 = words2(t2);
				stj_u32(t113, t115, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t116[j] as usize * 352));
				live = live & !t113;
			}
			if any(&live) {
				x5 = t23;
				let mut t117 = live;
				loop {
					let t118 = ix_on(t117, t2);
					let t119 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t118, 352);
					let t120 = clt_r(x5, t119);
					let t121 = ix_on(t117, t4);
					let t122 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t121, 80);
					let t123 = clt_r(x5, t122);
					let t124 = t120 & t123;
					let t125 = t117 & t124;
					let mut t126: R<2> = t124;
					if any(&t125) {
						let t127 = ix_on(t125, t4);
						let t128 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t127, 80);
						let t129: R<2> = lo(x5);
						let t130 = t128 + cat_w(t129, Z2);
						let t131 = lda_u8(t130, t125);
						let t132: R<2>;
						let t133 = bits(&t125);
						if t133.count_ones() <= 2 {
							let t134 = words2(x5);
							let mut t135 = [0u32; 8];
							let mut t136 = t133;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t134[j]);
								t135[j] = t137;
							}
							t132 = regs2(t135);
						} else {
							let t138: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
							let t139: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
							let t140 = cat_w(lo(t138), lo(t139));
							let t141 = splat64(x0b as usize as u64) + t140;
							let t142 = cat_w(lo(t141), hi(t141));
							t132 = i1f7911cc5fc8b50a(l, lid0, t125, t142, x5);
						}
						let t143 = ceq_r(t131, t132);
						t126 = bsl_r(t125, t143, t126);
					}
					t117 = t117 & t126;
					if !any(&t117) { break; }
					let t144 = x5;
					x5 = x5 - t117;
				}
				x6 = 0u32;
				let mut t145 = live;
				loop {
					let mut t146 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
					if (((x6) < (2u32))) {
						let t147 = ix_on(t145, t2);
						let t148 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t147, 352);
						t146 = clt_r(x5, t148);
					}
					t145 = t145 & t146;
					if !any(&t145) { break; }
					let mut t149 = Z2;
					let mut t150 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
					if (((x6) == (1u32))) {
						let t151 = ix_on(t145, t2);
						let t152 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t151, 352);
						let t153 = splat(1u32);
						t150 = ceq_r(t152, t153);
					}
					let t154 = ix_on(t145, t4);
					let t155 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t154, 80);
					let t156 = ne64(t155, splat64(0u64));
					let t157 = t150 & t156;
					let t158 = ix_on(t145, t4);
					let t159 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t158, 80);
					let t160 = cne_r(t159, t14);
					let t161 = t157 & t160;
					let t162 = t145 & t161;
					if any(&t162) {
						let t163 = ix_on(t162, t4);
						let t164 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t163, 80);
						let t165: R<2>;
						let t166 = bits(&t162);
						if t166.count_ones() <= 2 {
							let mut t167 = [0u32; 8];
							let mut t168 = t166;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
								t167[j] = t169;
							}
							t165 = regs2(t167);
						} else {
							let t170: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
							let t171: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
							let t172 = cat_w(lo(t170), lo(t171));
							let t173 = splat64(x0b as usize as u64) + t172;
							let t174 = cat_w(lo(t173), hi(t173));
							t165 = i1f7911cc5fc8b50a(l, lid0, t162, t174, t23);
						}
						let t175: R<4>;
						let t176 = bits(&t162);
						if t176.count_ones() <= 2 {
							let t177 = words4(t164);
							let t178 = words2(t165);
							let mut t179 = [0u32; 16];
							let mut t180 = t176;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t177[8 + j] as u64) << 32 | t177[j] as u64) as usize as *const u8, t178[j]);
								let t182: u64 = t181 as usize as u64;
								t179[j] = t182 as u32;
								t179[8 + j] = (t182 >> 32) as u32;
							}
							t175 = regs4(t179);
						} else {
							t175 = i36d67f34075042e9(l, lid0, t162, t164, t165);
						}
						x7 = t175;
						let t183 = addrs_w(x7, t162);
						let t184 = ne64(x7, splat64(0u64));
						let t185 = t162 & t184;
						if any(&t185) {
							let t186: R<4>;
							let t187 = bits(&t185);
							if t187.count_ones() <= 2 {
								let mut t188 = [0u32; 16];
								let mut t189 = t187;
								while t189 != 0 {
									let j = t189.trailing_zeros() as usize;
									t189 &= t189 - 1;
									let t190 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
									let t191: u64 = t190 as u64;
									t188[j] = t191 as u32;
									t188[8 + j] = (t191 >> 32) as u32;
								}
								t186 = regs4(t188);
							} else {
								let t192: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
								let t193: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
								let t194 = cat_w(lo(t192), lo(t193));
								let t195 = splat64(x0b as usize as u64) + t194;
								let t196 = cat_w(lo(t195), hi(t195));
								t186 = if5b4bcc41cd9f87d(l, lid0, t185, t196, 0u32);
							}
							let t197 = i581794477f5ef7a3(l, lid0, t185, x7, t186);
							let t198 = ix_on(t185, t4);
							let t199 = ld_u32((t197.as_ptr() as *const u8) as *const u8, t198, 8);
							x8_0 = bsl_r(t185, t199, x8_0);
							let t200 = ix_on(t185, t4);
							let t201 = ld_u32((t197.as_ptr() as *const u8).wrapping_add(4) as *const u8, t200, 8);
							x8_4 = bsl_r(t185, t201, x8_4);
							let t202 = splat(5u32);
							let t203 = words2(t2);
							stj_u32(t185, t202, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t203[j] as usize * 352));
							let t204 = x7 + splat64(136u64);
							let t205: [usize; 8] = core::array::from_fn(|j| t183[j].wrapping_add(136u64 as u64 as usize));
							let t206 = ix_on(t185, t4);
							let t207 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t206, 80);
							let t208 = t204 - t207;
							let t209: u64 = 1i64 as u64;
							let t210 = splat(t209 as u32);
							let t211 = splat((t209 >> 32) as u32);
							let (mut t212xl, mut t212xh, mut t212yl, mut t212yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t212xl.as_mut_ptr().add(0), t208[0]); vst1q_u32(t212xh.as_mut_ptr().add(0), t208[2]); vst1q_u32(t212yl.as_mut_ptr().add(0), t210[0]); vst1q_u32(t212yh.as_mut_ptr().add(0), t211[0]);
							vst1q_u32(t212xl.as_mut_ptr().add(4), t208[1]); vst1q_u32(t212xh.as_mut_ptr().add(4), t208[3]); vst1q_u32(t212yl.as_mut_ptr().add(4), t210[1]); vst1q_u32(t212yh.as_mut_ptr().add(4), t211[1]);
							for j in 0..8 { let q = (((t212xh[j] as u64) << 32 | t212xl[j] as u64) as i64).checked_div(((t212yh[j] as u64) << 32 | t212yl[j] as u64) as i64).unwrap_or(0) as u64; t212xl[j] = q as u32; t212xh[j] = (q >> 32) as u32; }
							let t213: R<2> = R([vld1q_u32(t212xl.as_ptr().add(0)), vld1q_u32(t212xl.as_ptr().add(4))]);
							let t214: R<2> = R([vld1q_u32(t212xh.as_ptr().add(0)), vld1q_u32(t212xh.as_ptr().add(4))]);
							let t215 = cat_w(t213, t214);
							let t216: R<2> = lo(t215);
							let t217 = words2(t2);
							stj_u32(t185, t216, |j| (x0b.wrapping_add(336u64 as usize) as *mut u8).add(t217[j] as usize * 352));
							let t218 = words2(t2);
							stj_u32(t185, x8_0, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t218[j] as usize * 352));
							let t219 = words2(t2);
							stj_u32(t185, x8_4, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t219[j] as usize * 352));
							live = live & !t185;
						}
					}
					let t220: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t145[r], live[r]), t149[r])));
					if any(&t220) {
						x9 = 0u32;
						let t221: R<2>;
						let t222 = bits(&t220);
						if t222.count_ones() <= 2 {
							let mut t223 = [0u32; 8];
							let mut t224 = t222;
							while t224 != 0 {
								let j = t224.trailing_zeros() as usize;
								t224 &= t224 - 1;
								let t225: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
								let t226 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t225);
								t223[j] = t226;
							}
							t221 = regs2(t223);
						} else {
							t221 = if0d8b5b59f0be40f(l, lid0, t220, t0.as_ptr() as *const u8, 0u32);
						}
						x10 = t221;
						let mut t227 = t220;
						loop {
							let t228 = splat(x9);
							let t229 = clt_r(t228, x10);
							t227 = t227 & t229;
							if !any(&t227) { break; }
							let mut t230 = Z2;
							let t231: R<4>;
							let t232 = bits(&t227);
							if t232.count_ones() <= 2 {
								let mut t233 = [0u32; 16];
								let mut t234 = t232;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t236 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t235, x9);
									let t237: u64 = t236 as usize as u64;
									t233[j] = t237 as u32;
									t233[8 + j] = (t237 >> 32) as u32;
								}
								t231 = regs4(t233);
							} else {
								t231 = ia40b53429d39a233(l, lid0, t227, t0.as_ptr() as *const u8, 0u32, x9);
							}
							x11 = t231;
							let t238 = addrs_w(x11, t227);
							let t239 = x11 + splat64(0u64);
							let t240: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add(0u64 as u64 as usize));
							x12 = ldj_u32(|j| (t240[j] as *const u8) as *const u8);
							let t241 = x11 + splat64(4u64);
							let t242: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add(4u64 as u64 as usize));
							x13 = ldj_u32(|j| (t242[j] as *const u8) as *const u8);
							let t243: R<2>;
							if ((x6) == (0u32)) {
								let t244 = ceq_r(x13, t14);
								let t245 = ix_on(t227, t2);
								let t246 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t245, 352);
								let t247 = cge_r(x12, t246);
								let t248 = t244 & t247;
								t243 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t248[r])));
							} else {
								let t249 = ceq_r(x13, t23);
								let t250 = ix_on(t227, t2);
								let t251 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t250, 352);
								let t252 = ceq_r(x12, t251);
								let t253 = t249 & t252;
								t243 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t253[r])));
							}
							x14 = tst_r(t243, t243);
							x15 = 0u32;
							let mut t254 = t227;
							loop {
								let t255 = ix_on(t254, t2);
								let t256 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t255, 352);
								let t257 = splat(x15);
								let t258 = clt_r(t257, t256);
								let t259 = t258 & x14;
								t254 = t254 & t259;
								if !any(&t254) { break; }
								let t260: R<2>;
								let t261 = bits(&t254);
								if t261.count_ones() <= 2 {
									let t262 = words4(x11);
									let mut t263 = [0u32; 8];
									let mut t264 = t261;
									while t264 != 0 {
										let j = t264.trailing_zeros() as usize;
										t264 &= t264 - 1;
										let t265 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t262[8 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, x15);
										t263[j] = t265;
									}
									t260 = regs2(t263);
								} else {
									t260 = ie75e9e4cef5c6720(l, lid0, t254, x11, x15);
								}
								let t266: R<2>;
								let t267 = bits(&t254);
								if t267.count_ones() <= 2 {
									let mut t268 = [0u32; 8];
									let mut t269 = t267;
									while t269 != 0 {
										let j = t269.trailing_zeros() as usize;
										t269 &= t269 - 1;
										let t270 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x15);
										t268[j] = t270;
									}
									t266 = regs2(t268);
								} else {
									let t271: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
									let t272: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
									let t273 = cat_w(lo(t271), lo(t272));
									let t274 = splat64(x0b as usize as u64) + t273;
									let t275 = cat_w(lo(t274), hi(t274));
									let t276 = splat(x15);
									t266 = i1f7911cc5fc8b50a(l, lid0, t254, t275, t276);
								}
								let t277 = ceq_r(t260, t266);
								x14 = bsl_r(t254, t277, x14);
								let t278 = t254 & live;
								let t279 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t280 = !x14;
							let t281 = t227 & t280;
							if any(&t281) {
								t230 = t230 | t281;
							}
							let t282: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t227[r], live[r]), t230[r])));
							if any(&t282) {
								if ((x6) == (0u32)) {
									let t283 = splat(4u32);
									let t284 = words2(t2);
									stj_u32(t282, t283, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t284[j] as usize * 352));
									let t285: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
									let t286: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
									let t287 = cat_w(lo(t285), lo(t286));
									let t288 = splat64(x0b as usize as u64) + t287;
									let t289 = cat_w(lo(t288), hi(t288));
									id28ab5bbdad88a6b(l, lid0, t282, t289, x11);
									live = live & !t282;
								}
								let t290: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t282[r], live[r]), t230[r])));
								if any(&t290) {
									x16 = splat64(2611923443488327891u64);
									x17 = 0u32;
									let mut t291 = t290;
									loop {
										let t292 = ix_on(t291, t2);
										let t293 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t292, 352);
										let t294 = splat(x17);
										let t295 = clt_r(t294, t293);
										t291 = t291 & t295;
										if !any(&t291) { break; }
										let t296 = ix_on(t291, t4);
										let t297 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t296, 80);
										let t298: R<4>;
										let t299 = bits(&t291);
										if t299.count_ones() <= 2 {
											let mut t300 = [0u32; 16];
											let mut t301 = t299;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x17);
												let t303: u64 = t302 as u64;
												t300[j] = t303 as u32;
												t300[8 + j] = (t303 >> 32) as u32;
											}
											t298 = regs4(t300);
										} else {
											let t304: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
											let t305: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
											let t306 = cat_w(lo(t304), lo(t305));
											let t307 = splat64(x0b as usize as u64) + t306;
											let t308 = cat_w(lo(t307), hi(t307));
											t298 = if5b4bcc41cd9f87d(l, lid0, t291, t308, x17);
										}
										let t309 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t291)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t297)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x16)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t298)))));
										x16 = bsl_w(t291, t309, x16);
										let t310 = t291 & live;
										let t311 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t312 = ix_on(t290, t4);
									let t313 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t312, 80);
									x18 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_group(::rerail_ukl_lanes::of_mask::<8>(words2(t290)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t313)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x16)))));
									let t314 = splat(1u32);
									let t315 = words2(t2);
									stj_u32(t290, t314, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t315[j] as usize * 352));
									let t316 = splat(x9);
									let t317 = words2(t2);
									stj_u32(t290, t316, |j| (x0b.wrapping_add(320u64 as usize) as *mut u8).add(t317[j] as usize * 352));
									let t318 = shr64(x18, 32u64 as u32);
									let t319: R<2> = lo(t318);
									let t320 = words2(t2);
									stj_u32(t290, t319, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t320[j] as usize * 352));
									let t321 = ix_on(t290, t2);
									let t322 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t321, 352);
									let t323: R<2> = lo(x18);
									let t324 = t322 + t323;
									let t325 = words2(t2);
									stj_u32(t290, t324, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t325[j] as usize * 352));
									live = live & !t290;
								}
							}
							let t326 = t227 & live;
							let t327 = x9;
							x9 = x9.wrapping_add(1u32);
							t227 = t227 & live;
						}
					}
					let t328 = t145 & live;
					let t329 = x6;
					x6 = x6.wrapping_add(1u32);
					t145 = t145 & live;
				}
				if any(&live) {
					let t330 = ceq_r(x5, t23);
					let t331 = live & t330;
					{
						live = live & !t331;
					}
					if any(&live) {
						let t332 = ix_on(live, t4);
						x19 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t332, 80);
						let t333 = ix_on(live, t4);
						x20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t333, 80);
						let mut t334 = live;
						loop {
							let t335 = clt_r(x19, x20);
							t334 = t334 & t335;
							if !any(&t334) { break; }
							let t336 = x19 + x20;
							x21 = R(core::array::from_fn(|r| vshlq_u32(t336[r], vdupq_n_s32(-1))));
							let t337: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(352))));
							let t338: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(352))));
							let t339 = cat_w(lo(t337), lo(t338));
							let t340 = splat64(x0b as usize as u64) + t339;
							let t341 = cat_w(lo(t340), hi(t340));
							let t342 = i538947ad6d74f4fa(l, lid0, t334, t341, t0.as_ptr() as *const u8, 0u32, x21, x5);
							let t343 = splat(0i32 as u32);
							let t344: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t342[r]), vreinterpretq_s32_u32(t343[r]))));
							let t345 = t334 & t344;
							{
								let t346 = splat(1u32);
								let t347 = x21 + t346;
								x19 = bsl_r(t345, t347, x19);
							}
							let t348 = t334 & !t344;
							{
								x20 = bsl_r(t348, x21, x20);
							}
						}
						let t349 = words2(t2);
						stj_u32(live, t23, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t349[j] as usize * 352));
						let t350 = words2(t2);
						stj_u32(live, x5, |j| (x0b.wrapping_add(332u64 as usize) as *mut u8).add(t350[j] as usize * 352));
						let t351 = words2(t2);
						stj_u32(live, x19, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t351[j] as usize * 352));
					}
				}
			}
		}
	}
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

/// `clif_tape_number`.
pub(super) unsafe fn i87129fac9eadec58(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2 = ceq_r(*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>), t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = id5b09db288089ba1(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i4b7522251c5bba93(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = bsl_r(live, t5, res);
		live = live & !live;
	}
	res
}

/// `wave_join_write_items_inner`.
pub(super) unsafe fn i871aead90f4b15cb(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
							let t25 = i11d24e6fb9d5f9a6(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i11d24e6fb9d5f9a6(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `state_end`.
pub(super) unsafe fn i8814d466cdc1eeaa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = iec503604b649e4ea(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(7);
		let t6 = words2(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `enc_join`.
pub(super) unsafe fn i881b29b49688b8fd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0.wrapping_add(240usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 88];
	let mut x3: *const u8 = core::ptr::null();
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: i64 = 0;
	let mut x10: i64 = 0;
	let mut x13: u32 = 0;
	let mut x11_0: u64 = 0;
	let mut x12_0: u64 = 0;
	let mut x11_8: i64 = 0;
	let mut x12_8: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = a0;
	((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t0 = i2cd832293d347ab1(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i49603c8a2b0ca8f2(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = i5448c2ef59dd0f74(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
		x9 = (x3.wrapping_add((x7 as u64) as usize) as *const i64).read_unaligned();
		x10 = (x3.wrapping_add((x7.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		x11_0 = (x3.wrapping_add((x7.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned();
		x11_8 = (x3.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned();
		x12_0 = (x3.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
		x12_8 = (x3.wrapping_add((x7.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned();
		x13 = (x3.wrapping_add((x7.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
		(x3.wrapping_add((x7.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
		(x3.wrapping_add((x7.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		let t2: i64;
		if ((x9) < (((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned())) {
			t2 = x9;
		} else {
			t2 = ((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(t2);
		let t3: i64;
		if ((x10) > (((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned())) {
			t3 = x10;
		} else {
			t3 = ((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(t3);
		let t4: i64;
		if ((x9) > (((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned())) {
			t4 = x9;
		} else {
			t4 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(t4);
		let mut t5 = [0u8; 16];
		(t5.as_mut_ptr().add(0) as *mut u64).write_unaligned(x11_0);
		(t5.as_mut_ptr().add(8) as *mut i64).write_unaligned(x11_8);
		let t6 = icd06b74128c6fbb7(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i6ace19d42906bf5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = if225c84a66c80da6(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
		((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add((x8 as u64).wrapping_mul(t9 as u64)));
		let mut t10: bool = x5;
		if !t10 {
			t10 = x13.wrapping_shr(16u32 as u32) != 0u32;
		}
		x5 = t10;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12: i64;
	if ((a1) == (0u32)) {
		t12 = 0i64;
	} else {
		t12 = i645e444bce9c32cb(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = i645e444bce9c32cb(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = ibd7d757c3beef502(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(t13);
	(x3.wrapping_add((x2 as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(56u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(64u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(72u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(80u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const i64).read_unaligned());
	let t15: u32;
	if x5 {
		t15 = 1u32;
	} else {
		t15 = 0u32;
	}
	(x3.wrapping_add((x2.wrapping_add(88u32) as u64) as usize) as *mut u32).write_unaligned(t15);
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

