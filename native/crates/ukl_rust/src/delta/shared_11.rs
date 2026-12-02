//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_work`.
pub(super) unsafe fn i92c07ec605e27bd4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 280);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 280);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12 = cne_r(t10, t11);
	let t13 = t9 | t12;
	let t14 = live & t13;
	{
		let t15 = splat64(0u64);
		res = bsl_w(t14, t15, res);
		live = live & !t14;
	}
	if any(&live) {
		let t16 = ix_on(live, t0);
		let t17 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t16, 280);
		let t18 = t17 + splat64(0u64.wrapping_mul(4u64));
		let t19 = lda_u32(t18, live);
		let t20 = x2 + splat64(16u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t22 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t23 = shr64(t22, 32u64 as u32);
		let t24: R<2> = lo(t23);
		let t25 = ceq_r(t19, t24);
		let mut t26 = Z4;
		let t27 = live & t25;
		let t28 = live & !t25;
		if any(&t27) {
			let t29 = ix_on(t27, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 280);
			let t31 = ix_on(t27, t0);
			let t32 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t31, 280);
			let t33 = t32 + splat64(1u64.wrapping_mul(4u64));
			let t34 = lda_u32(t33, t27);
			let t35: R<2> = lo(t34);
			let t36 = t30 - cat_w(t35, Z2);
			t26 = bsl_w(t27, t36, t26);
		}
		if any(&t28) {
			let t37 = ix_on(t28, t0);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t37, 280);
			let t39 = t38 + splat64(0u64.wrapping_mul(4u64));
			let t40 = lda_u32(t39, t28);
			let t41 = Z2;
			let t42 = ceq_r(t40, t41);
			let mut t43 = Z4;
			let t44 = t28 & t42;
			let t45 = t28 & !t42;
			{
				let t46 = splat64(0u64);
				t43 = bsl_w(t44, t46, t43);
			}
			if any(&t45) {
				let t47 = ix_on(t45, t0);
				let t48 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t47, 280);
				let t49 = t48 + splat64(2u64.wrapping_mul(4u64));
				let t50 = lda_u32(t49, t45);
				let t51 = x2 + splat64(16u64);
				let t52: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
				let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
				let t54 = shr64(t53, 32u64 as u32);
				let t55: R<2> = lo(t54);
				let t56 = ceq_r(t50, t55);
				let mut t57 = Z4;
				let t58 = t45 & t56;
				let t59 = t45 & !t56;
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t60, 280);
					let t62 = ix_on(t58, t0);
					let t63 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t62, 280);
					let t64 = t63 + splat64(3u64.wrapping_mul(4u64));
					let t65 = lda_u32(t64, t58);
					let t66: R<2> = lo(t65);
					let t67 = t61 - cat_w(t66, Z2);
					t57 = bsl_w(t58, t67, t57);
				}
				if any(&t59) {
					let t68 = ix_on(t59, t0);
					let t69 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t68, 280);
					let t70 = t69 + splat64(2u64.wrapping_mul(4u64));
					let t71 = lda_u32(t70, t59);
					let t72 = ceq_r(t71, t41);
					let mut t73 = Z4;
					let t74 = t59 & t72;
					let t75 = t59 & !t72;
					{
						let t76 = splat64(0u64);
						t73 = bsl_w(t74, t76, t73);
					}
					if any(&t75) {
						let t77 = ix_on(t75, t0);
						let t78 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t77, 280);
						let t79 = t78 + splat64(4u64.wrapping_mul(4u64));
						let t80 = lda_u32(t79, t75);
						let t81 = x2 + splat64(16u64);
						let t82: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
						let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
						let t84 = shr64(t83, 32u64 as u32);
						let t85: R<2> = lo(t84);
						let t86 = ceq_r(t80, t85);
						let mut t87 = Z4;
						let t88 = t75 & t86;
						let t89 = t75 & !t86;
						if any(&t88) {
							let t90 = ix_on(t88, t0);
							let t91 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t90, 280);
							let t92 = ix_on(t88, t0);
							let t93 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t92, 280);
							let t94 = t93 + splat64(5u64.wrapping_mul(4u64));
							let t95 = lda_u32(t94, t88);
							let t96: R<2> = lo(t95);
							let t97 = t91 - cat_w(t96, Z2);
							t87 = bsl_w(t88, t97, t87);
						}
						if any(&t89) {
							let t98 = ix_on(t89, t0);
							let t99 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t98, 280);
							let t100 = t99 + splat64(4u64.wrapping_mul(4u64));
							let t101 = lda_u32(t100, t89);
							let t102 = ceq_r(t101, t41);
							let mut t103 = Z4;
							let t104 = t89 & t102;
							let t105 = t89 & !t102;
							{
								let t106 = splat64(0u64);
								t103 = bsl_w(t104, t106, t103);
							}
							if any(&t105) {
								let t107 = ix_on(t105, t0);
								let t108 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t107, 280);
								let t109 = t108 + splat64(6u64.wrapping_mul(4u64));
								let t110 = lda_u32(t109, t105);
								let t111 = x2 + splat64(16u64);
								let t112: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
								let t113 = ldj_u64(|j| (t112[j] as *const u8) as *const u8);
								let t114 = shr64(t113, 32u64 as u32);
								let t115: R<2> = lo(t114);
								let t116 = ceq_r(t110, t115);
								let mut t117 = Z4;
								let t118 = t105 & t116;
								let t119 = t105 & !t116;
								if any(&t118) {
									let t120 = ix_on(t118, t0);
									let t121 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t120, 280);
									let t122 = ix_on(t118, t0);
									let t123 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t122, 280);
									let t124 = t123 + splat64(7u64.wrapping_mul(4u64));
									let t125 = lda_u32(t124, t118);
									let t126: R<2> = lo(t125);
									let t127 = t121 - cat_w(t126, Z2);
									t117 = bsl_w(t118, t127, t117);
								}
								if any(&t119) {
									let t128 = ix_on(t119, t0);
									let t129 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t128, 280);
									let t130 = t129 + splat64(6u64.wrapping_mul(4u64));
									let t131 = lda_u32(t130, t119);
									let t132 = ceq_r(t131, t41);
									let mut t133 = Z4;
									let t134 = t119 & t132;
									let t135 = t119 & !t132;
									{
										let t136 = splat64(0u64);
										t133 = bsl_w(t134, t136, t133);
									}
									if any(&t135) {
										let t137 = ix_on(t135, t0);
										let t138 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t137, 280);
										let t139 = t138 + splat64(8u64.wrapping_mul(4u64));
										let t140 = lda_u32(t139, t135);
										let t141 = x2 + splat64(16u64);
										let t142: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
										let t143 = ldj_u64(|j| (t142[j] as *const u8) as *const u8);
										let t144 = shr64(t143, 32u64 as u32);
										let t145: R<2> = lo(t144);
										let t146 = ceq_r(t140, t145);
										let mut t147 = Z4;
										let t148 = t135 & t146;
										let t149 = t135 & !t146;
										if any(&t148) {
											let t150 = ix_on(t148, t0);
											let t151 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t150, 280);
											let t152 = ix_on(t148, t0);
											let t153 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t152, 280);
											let t154 = t153 + splat64(9u64.wrapping_mul(4u64));
											let t155 = lda_u32(t154, t148);
											let t156: R<2> = lo(t155);
											let t157 = t151 - cat_w(t156, Z2);
											t147 = bsl_w(t148, t157, t147);
										}
										if any(&t149) {
											let t158 = ix_on(t149, t0);
											let t159 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t158, 280);
											let t160 = t159 + splat64(8u64.wrapping_mul(4u64));
											let t161 = lda_u32(t160, t149);
											let t162 = ceq_r(t161, t41);
											let mut t163 = Z4;
											let t164 = t149 & t162;
											let t165 = t149 & !t162;
											{
												let t166 = splat64(0u64);
												t163 = bsl_w(t164, t166, t163);
											}
											if any(&t165) {
												let t167 = ix_on(t165, t0);
												let t168 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t167, 280);
												let t169 = t168 + splat64(10u64.wrapping_mul(4u64));
												let t170 = lda_u32(t169, t165);
												let t171 = x2 + splat64(16u64);
												let t172: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
												let t173 = ldj_u64(|j| (t172[j] as *const u8) as *const u8);
												let t174 = shr64(t173, 32u64 as u32);
												let t175: R<2> = lo(t174);
												let t176 = ceq_r(t170, t175);
												let mut t177 = Z4;
												let t178 = t165 & t176;
												let t179 = t165 & !t176;
												if any(&t178) {
													let t180 = ix_on(t178, t0);
													let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t180, 280);
													let t182 = ix_on(t178, t0);
													let t183 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t182, 280);
													let t184 = t183 + splat64(11u64.wrapping_mul(4u64));
													let t185 = lda_u32(t184, t178);
													let t186: R<2> = lo(t185);
													let t187 = t181 - cat_w(t186, Z2);
													t177 = bsl_w(t178, t187, t177);
												}
												if any(&t179) {
													let t188 = ix_on(t179, t0);
													let t189 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t188, 280);
													let t190 = t189 + splat64(10u64.wrapping_mul(4u64));
													let t191 = lda_u32(t190, t179);
													let t192 = ceq_r(t191, t41);
													let mut t193 = Z4;
													let t194 = t179 & t192;
													let t195 = t179 & !t192;
													{
														let t196 = splat64(0u64);
														t193 = bsl_w(t194, t196, t193);
													}
													if any(&t195) {
														let t197 = ix_on(t195, t0);
														let t198 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t197, 280);
														let t199 = t198 + splat64(12u64.wrapping_mul(4u64));
														let t200 = lda_u32(t199, t195);
														let t201 = x2 + splat64(16u64);
														let t202: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
														let t203 = ldj_u64(|j| (t202[j] as *const u8) as *const u8);
														let t204 = shr64(t203, 32u64 as u32);
														let t205: R<2> = lo(t204);
														let t206 = ceq_r(t200, t205);
														let mut t207 = Z4;
														let t208 = t195 & t206;
														let t209 = t195 & !t206;
														if any(&t208) {
															let t210 = ix_on(t208, t0);
															let t211 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t210, 280);
															let t212 = ix_on(t208, t0);
															let t213 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t212, 280);
															let t214 = t213 + splat64(13u64.wrapping_mul(4u64));
															let t215 = lda_u32(t214, t208);
															let t216: R<2> = lo(t215);
															let t217 = t211 - cat_w(t216, Z2);
															t207 = bsl_w(t208, t217, t207);
														}
														if any(&t209) {
															let t218 = ix_on(t209, t0);
															let t219 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t218, 280);
															let t220 = t219 + splat64(12u64.wrapping_mul(4u64));
															let t221 = lda_u32(t220, t209);
															let t222 = ceq_r(t221, t41);
															let mut t223 = Z4;
															let t224 = t209 & t222;
															let t225 = t209 & !t222;
															{
																let t226 = splat64(0u64);
																t223 = bsl_w(t224, t226, t223);
															}
															if any(&t225) {
																let t227 = ix_on(t225, t0);
																let t228 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t227, 280);
																let t229 = t228 + splat64(14u64.wrapping_mul(4u64));
																let t230 = lda_u32(t229, t225);
																let t231 = x2 + splat64(16u64);
																let t232: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																let t233 = ldj_u64(|j| (t232[j] as *const u8) as *const u8);
																let t234 = shr64(t233, 32u64 as u32);
																let t235: R<2> = lo(t234);
																let t236 = ceq_r(t230, t235);
																let mut t237 = Z4;
																let t238 = t225 & t236;
																let t239 = t225 & !t236;
																if any(&t238) {
																	let t240 = ix_on(t238, t0);
																	let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t240, 280);
																	let t242 = ix_on(t238, t0);
																	let t243 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t242, 280);
																	let t244 = t243 + splat64(15u64.wrapping_mul(4u64));
																	let t245 = lda_u32(t244, t238);
																	let t246: R<2> = lo(t245);
																	let t247 = t241 - cat_w(t246, Z2);
																	t237 = bsl_w(t238, t247, t237);
																}
																if any(&t239) {
																	let t248 = ix_on(t239, t0);
																	let t249 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t248, 280);
																	let t250 = t249 + splat64(14u64.wrapping_mul(4u64));
																	let t251 = lda_u32(t250, t239);
																	let t252 = ceq_r(t251, t41);
																	let mut t253 = Z4;
																	let t254 = t239 & t252;
																	let t255 = t239 & !t252;
																	{
																		let t256 = splat64(0u64);
																		t253 = bsl_w(t254, t256, t253);
																	}
																	if any(&t255) {
																		let t257 = ix_on(t255, t0);
																		let t258 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t257, 280);
																		let t259 = t258 + splat64(16u64.wrapping_mul(4u64));
																		let t260 = lda_u32(t259, t255);
																		let t261 = x2 + splat64(16u64);
																		let t262: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																		let t263 = ldj_u64(|j| (t262[j] as *const u8) as *const u8);
																		let t264 = shr64(t263, 32u64 as u32);
																		let t265: R<2> = lo(t264);
																		let t266 = ceq_r(t260, t265);
																		let mut t267 = Z4;
																		let t268 = t255 & t266;
																		let t269 = t255 & !t266;
																		if any(&t268) {
																			let t270 = ix_on(t268, t0);
																			let t271 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t270, 280);
																			let t272 = ix_on(t268, t0);
																			let t273 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t272, 280);
																			let t274 = t273 + splat64(17u64.wrapping_mul(4u64));
																			let t275 = lda_u32(t274, t268);
																			let t276: R<2> = lo(t275);
																			let t277 = t271 - cat_w(t276, Z2);
																			t267 = bsl_w(t268, t277, t267);
																		}
																		if any(&t269) {
																			let t278 = ix_on(t269, t0);
																			let t279 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t278, 280);
																			let t280 = t279 + splat64(16u64.wrapping_mul(4u64));
																			let t281 = lda_u32(t280, t269);
																			let t282 = ceq_r(t281, t41);
																			let mut t283 = Z4;
																			let t284 = t269 & t282;
																			let t285 = t269 & !t282;
																			{
																				let t286 = splat64(0u64);
																				t283 = bsl_w(t284, t286, t283);
																			}
																			if any(&t285) {
																				let t287 = ix_on(t285, t0);
																				let t288 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t287, 280);
																				let t289 = t288 + splat64(18u64.wrapping_mul(4u64));
																				let t290 = lda_u32(t289, t285);
																				let t291 = x2 + splat64(16u64);
																				let t292: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																				let t293 = ldj_u64(|j| (t292[j] as *const u8) as *const u8);
																				let t294 = shr64(t293, 32u64 as u32);
																				let t295: R<2> = lo(t294);
																				let t296 = ceq_r(t290, t295);
																				let mut t297 = Z4;
																				let t298 = t285 & t296;
																				let t299 = t285 & !t296;
																				if any(&t298) {
																					let t300 = ix_on(t298, t0);
																					let t301 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t300, 280);
																					let t302 = ix_on(t298, t0);
																					let t303 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t302, 280);
																					let t304 = t303 + splat64(19u64.wrapping_mul(4u64));
																					let t305 = lda_u32(t304, t298);
																					let t306: R<2> = lo(t305);
																					let t307 = t301 - cat_w(t306, Z2);
																					t297 = bsl_w(t298, t307, t297);
																				}
																				if any(&t299) {
																					let t308 = ix_on(t299, t0);
																					let t309 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t308, 280);
																					let t310 = t309 + splat64(18u64.wrapping_mul(4u64));
																					let t311 = lda_u32(t310, t299);
																					let t312 = ceq_r(t311, t41);
																					let mut t313 = Z4;
																					let t314 = t299 & t312;
																					let t315 = t299 & !t312;
																					{
																						let t316 = splat64(0u64);
																						t313 = bsl_w(t314, t316, t313);
																					}
																					if any(&t315) {
																						let t317 = ix_on(t315, t0);
																						let t318 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t317, 280);
																						let t319 = t318 + splat64(20u64.wrapping_mul(4u64));
																						let t320 = lda_u32(t319, t315);
																						let t321 = x2 + splat64(16u64);
																						let t322: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																						let t323 = ldj_u64(|j| (t322[j] as *const u8) as *const u8);
																						let t324 = shr64(t323, 32u64 as u32);
																						let t325: R<2> = lo(t324);
																						let t326 = ceq_r(t320, t325);
																						let mut t327 = Z4;
																						let t328 = t315 & t326;
																						let t329 = t315 & !t326;
																						if any(&t328) {
																							let t330 = ix_on(t328, t0);
																							let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t330, 280);
																							let t332 = ix_on(t328, t0);
																							let t333 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t332, 280);
																							let t334 = t333 + splat64(21u64.wrapping_mul(4u64));
																							let t335 = lda_u32(t334, t328);
																							let t336: R<2> = lo(t335);
																							let t337 = t331 - cat_w(t336, Z2);
																							t327 = bsl_w(t328, t337, t327);
																						}
																						if any(&t329) {
																							let t338 = ix_on(t329, t0);
																							let t339 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t338, 280);
																							let t340 = t339 + splat64(20u64.wrapping_mul(4u64));
																							let t341 = lda_u32(t340, t329);
																							let t342 = ceq_r(t341, t41);
																							let mut t343 = Z4;
																							let t344 = t329 & t342;
																							let t345 = t329 & !t342;
																							{
																								let t346 = splat64(0u64);
																								t343 = bsl_w(t344, t346, t343);
																							}
																							if any(&t345) {
																								let t347 = ix_on(t345, t0);
																								let t348 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t347, 280);
																								let t349 = t348 + splat64(22u64.wrapping_mul(4u64));
																								let t350 = lda_u32(t349, t345);
																								let t351 = x2 + splat64(16u64);
																								let t352: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																								let t353 = ldj_u64(|j| (t352[j] as *const u8) as *const u8);
																								let t354 = shr64(t353, 32u64 as u32);
																								let t355: R<2> = lo(t354);
																								let t356 = ceq_r(t350, t355);
																								let mut t357 = Z4;
																								let t358 = t345 & t356;
																								let t359 = t345 & !t356;
																								if any(&t358) {
																									let t360 = ix_on(t358, t0);
																									let t361 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t360, 280);
																									let t362 = ix_on(t358, t0);
																									let t363 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t362, 280);
																									let t364 = t363 + splat64(23u64.wrapping_mul(4u64));
																									let t365 = lda_u32(t364, t358);
																									let t366: R<2> = lo(t365);
																									let t367 = t361 - cat_w(t366, Z2);
																									t357 = bsl_w(t358, t367, t357);
																								}
																								if any(&t359) {
																									let t368 = ix_on(t359, t0);
																									let t369 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t368, 280);
																									let t370 = t369 + splat64(22u64.wrapping_mul(4u64));
																									let t371 = lda_u32(t370, t359);
																									let t372 = ceq_r(t371, t41);
																									let mut t373 = Z4;
																									let t374 = t359 & t372;
																									let t375 = t359 & !t372;
																									{
																										let t376 = splat64(0u64);
																										t373 = bsl_w(t374, t376, t373);
																									}
																									if any(&t375) {
																										let t377 = ix_on(t375, t0);
																										let t378 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t377, 280);
																										let t379 = t378 + splat64(24u64.wrapping_mul(4u64));
																										let t380 = lda_u32(t379, t375);
																										let t381 = x2 + splat64(16u64);
																										let t382: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																										let t383 = ldj_u64(|j| (t382[j] as *const u8) as *const u8);
																										let t384 = shr64(t383, 32u64 as u32);
																										let t385: R<2> = lo(t384);
																										let t386 = ceq_r(t380, t385);
																										let mut t387 = Z4;
																										let t388 = t375 & t386;
																										let t389 = t375 & !t386;
																										if any(&t388) {
																											let t390 = ix_on(t388, t0);
																											let t391 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t390, 280);
																											let t392 = ix_on(t388, t0);
																											let t393 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t392, 280);
																											let t394 = t393 + splat64(25u64.wrapping_mul(4u64));
																											let t395 = lda_u32(t394, t388);
																											let t396: R<2> = lo(t395);
																											let t397 = t391 - cat_w(t396, Z2);
																											t387 = bsl_w(t388, t397, t387);
																										}
																										if any(&t389) {
																											let t398 = ix_on(t389, t0);
																											let t399 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t398, 280);
																											let t400 = t399 + splat64(24u64.wrapping_mul(4u64));
																											let t401 = lda_u32(t400, t389);
																											let t402 = ceq_r(t401, t41);
																											let mut t403 = Z4;
																											let t404 = t389 & t402;
																											let t405 = t389 & !t402;
																											{
																												let t406 = splat64(0u64);
																												t403 = bsl_w(t404, t406, t403);
																											}
																											if any(&t405) {
																												let t407 = ix_on(t405, t0);
																												let t408 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t407, 280);
																												let t409 = t408 + splat64(26u64.wrapping_mul(4u64));
																												let t410 = lda_u32(t409, t405);
																												let t411 = x2 + splat64(16u64);
																												let t412: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																												let t413 = ldj_u64(|j| (t412[j] as *const u8) as *const u8);
																												let t414 = shr64(t413, 32u64 as u32);
																												let t415: R<2> = lo(t414);
																												let t416 = ceq_r(t410, t415);
																												let mut t417 = Z4;
																												let t418 = t405 & t416;
																												let t419 = t405 & !t416;
																												if any(&t418) {
																													let t420 = ix_on(t418, t0);
																													let t421 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t420, 280);
																													let t422 = ix_on(t418, t0);
																													let t423 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t422, 280);
																													let t424 = t423 + splat64(27u64.wrapping_mul(4u64));
																													let t425 = lda_u32(t424, t418);
																													let t426: R<2> = lo(t425);
																													let t427 = t421 - cat_w(t426, Z2);
																													t417 = bsl_w(t418, t427, t417);
																												}
																												if any(&t419) {
																													let t428 = ix_on(t419, t0);
																													let t429 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t428, 280);
																													let t430 = t429 + splat64(26u64.wrapping_mul(4u64));
																													let t431 = lda_u32(t430, t419);
																													let t432 = ceq_r(t431, t41);
																													let mut t433 = Z4;
																													let t434 = t419 & t432;
																													let t435 = t419 & !t432;
																													{
																														let t436 = splat64(0u64);
																														t433 = bsl_w(t434, t436, t433);
																													}
																													if any(&t435) {
																														let t437 = ix_on(t435, t0);
																														let t438 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t437, 280);
																														let t439 = t438 + splat64(28u64.wrapping_mul(4u64));
																														let t440 = lda_u32(t439, t435);
																														let t441 = x2 + splat64(16u64);
																														let t442: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																														let t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
																														let t444 = shr64(t443, 32u64 as u32);
																														let t445: R<2> = lo(t444);
																														let t446 = ceq_r(t440, t445);
																														let mut t447 = Z4;
																														let t448 = t435 & t446;
																														let t449 = t435 & !t446;
																														if any(&t448) {
																															let t450 = ix_on(t448, t0);
																															let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t450, 280);
																															let t452 = ix_on(t448, t0);
																															let t453 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t452, 280);
																															let t454 = t453 + splat64(29u64.wrapping_mul(4u64));
																															let t455 = lda_u32(t454, t448);
																															let t456: R<2> = lo(t455);
																															let t457 = t451 - cat_w(t456, Z2);
																															t447 = bsl_w(t448, t457, t447);
																														}
																														if any(&t449) {
																															let t458 = ix_on(t449, t0);
																															let t459 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t458, 280);
																															let t460 = t459 + splat64(28u64.wrapping_mul(4u64));
																															let t461 = lda_u32(t460, t449);
																															let t462 = ceq_r(t461, t41);
																															let mut t463 = Z4;
																															let t464 = t449 & t462;
																															let t465 = t449 & !t462;
																															{
																																let t466 = splat64(0u64);
																																t463 = bsl_w(t464, t466, t463);
																															}
																															if any(&t465) {
																																let t467 = ix_on(t465, t0);
																																let t468 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t467, 280);
																																let t469 = t468 + splat64(30u64.wrapping_mul(4u64));
																																let t470 = lda_u32(t469, t465);
																																let t471 = x2 + splat64(16u64);
																																let t472: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																let t473 = ldj_u64(|j| (t472[j] as *const u8) as *const u8);
																																let t474 = shr64(t473, 32u64 as u32);
																																let t475: R<2> = lo(t474);
																																let t476 = ceq_r(t470, t475);
																																let mut t477 = Z4;
																																let t478 = t465 & t476;
																																let t479 = t465 & !t476;
																																if any(&t478) {
																																	let t480 = ix_on(t478, t0);
																																	let t481 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t480, 280);
																																	let t482 = ix_on(t478, t0);
																																	let t483 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t482, 280);
																																	let t484 = t483 + splat64(31u64.wrapping_mul(4u64));
																																	let t485 = lda_u32(t484, t478);
																																	let t486: R<2> = lo(t485);
																																	let t487 = t481 - cat_w(t486, Z2);
																																	t477 = bsl_w(t478, t487, t477);
																																}
																																if any(&t479) {
																																	let t488 = ix_on(t479, t0);
																																	let t489 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t488, 280);
																																	let t490 = t489 + splat64(30u64.wrapping_mul(4u64));
																																	let t491 = lda_u32(t490, t479);
																																	let t492 = ceq_r(t491, t41);
																																	let mut t493 = Z4;
																																	let t494 = t479 & t492;
																																	let t495 = t479 & !t492;
																																	{
																																		let t496 = splat64(0u64);
																																		t493 = bsl_w(t494, t496, t493);
																																	}
																																	if any(&t495) {
																																		let t497 = ix_on(t495, t0);
																																		let t498 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t497, 280);
																																		let t499 = t498 + splat64(32u64.wrapping_mul(4u64));
																																		let t500 = lda_u32(t499, t495);
																																		let t501 = x2 + splat64(16u64);
																																		let t502: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																		let t503 = ldj_u64(|j| (t502[j] as *const u8) as *const u8);
																																		let t504 = shr64(t503, 32u64 as u32);
																																		let t505: R<2> = lo(t504);
																																		let t506 = ceq_r(t500, t505);
																																		let mut t507 = Z4;
																																		let t508 = t495 & t506;
																																		let t509 = t495 & !t506;
																																		if any(&t508) {
																																			let t510 = ix_on(t508, t0);
																																			let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t510, 280);
																																			let t512 = ix_on(t508, t0);
																																			let t513 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t512, 280);
																																			let t514 = t513 + splat64(33u64.wrapping_mul(4u64));
																																			let t515 = lda_u32(t514, t508);
																																			let t516: R<2> = lo(t515);
																																			let t517 = t511 - cat_w(t516, Z2);
																																			t507 = bsl_w(t508, t517, t507);
																																		}
																																		if any(&t509) {
																																			let t518 = ix_on(t509, t0);
																																			let t519 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t518, 280);
																																			let t520 = t519 + splat64(32u64.wrapping_mul(4u64));
																																			let t521 = lda_u32(t520, t509);
																																			let t522 = ceq_r(t521, t41);
																																			let mut t523 = Z4;
																																			let t524 = t509 & t522;
																																			let t525 = t509 & !t522;
																																			{
																																				let t526 = splat64(0u64);
																																				t523 = bsl_w(t524, t526, t523);
																																			}
																																			if any(&t525) {
																																				let t527 = ix_on(t525, t0);
																																				let t528 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t527, 280);
																																				let t529 = t528 + splat64(34u64.wrapping_mul(4u64));
																																				let t530 = lda_u32(t529, t525);
																																				let t531 = x2 + splat64(16u64);
																																				let t532: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																				let t533 = ldj_u64(|j| (t532[j] as *const u8) as *const u8);
																																				let t534 = shr64(t533, 32u64 as u32);
																																				let t535: R<2> = lo(t534);
																																				let t536 = ceq_r(t530, t535);
																																				let mut t537 = Z4;
																																				let t538 = t525 & t536;
																																				let t539 = t525 & !t536;
																																				if any(&t538) {
																																					let t540 = ix_on(t538, t0);
																																					let t541 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t540, 280);
																																					let t542 = ix_on(t538, t0);
																																					let t543 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t542, 280);
																																					let t544 = t543 + splat64(35u64.wrapping_mul(4u64));
																																					let t545 = lda_u32(t544, t538);
																																					let t546: R<2> = lo(t545);
																																					let t547 = t541 - cat_w(t546, Z2);
																																					t537 = bsl_w(t538, t547, t537);
																																				}
																																				if any(&t539) {
																																					let t548 = ix_on(t539, t0);
																																					let t549 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t548, 280);
																																					let t550 = t549 + splat64(34u64.wrapping_mul(4u64));
																																					let t551 = lda_u32(t550, t539);
																																					let t552 = ceq_r(t551, t41);
																																					let mut t553 = Z4;
																																					let t554 = t539 & t552;
																																					let t555 = t539 & !t552;
																																					{
																																						let t556 = splat64(0u64);
																																						t553 = bsl_w(t554, t556, t553);
																																					}
																																					if any(&t555) {
																																						let t557 = ix_on(t555, t0);
																																						let t558 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t557, 280);
																																						let t559 = t558 + splat64(36u64.wrapping_mul(4u64));
																																						let t560 = lda_u32(t559, t555);
																																						let t561 = x2 + splat64(16u64);
																																						let t562: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																						let t563 = ldj_u64(|j| (t562[j] as *const u8) as *const u8);
																																						let t564 = shr64(t563, 32u64 as u32);
																																						let t565: R<2> = lo(t564);
																																						let t566 = ceq_r(t560, t565);
																																						let mut t567 = Z4;
																																						let t568 = t555 & t566;
																																						let t569 = t555 & !t566;
																																						if any(&t568) {
																																							let t570 = ix_on(t568, t0);
																																							let t571 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t570, 280);
																																							let t572 = ix_on(t568, t0);
																																							let t573 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t572, 280);
																																							let t574 = t573 + splat64(37u64.wrapping_mul(4u64));
																																							let t575 = lda_u32(t574, t568);
																																							let t576: R<2> = lo(t575);
																																							let t577 = t571 - cat_w(t576, Z2);
																																							t567 = bsl_w(t568, t577, t567);
																																						}
																																						if any(&t569) {
																																							let t578 = ix_on(t569, t0);
																																							let t579 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t578, 280);
																																							let t580 = t579 + splat64(36u64.wrapping_mul(4u64));
																																							let t581 = lda_u32(t580, t569);
																																							let t582 = ceq_r(t581, t41);
																																							let mut t583 = Z4;
																																							let t584 = t569 & t582;
																																							let t585 = t569 & !t582;
																																							{
																																								let t586 = splat64(0u64);
																																								t583 = bsl_w(t584, t586, t583);
																																							}
																																							if any(&t585) {
																																								let t587 = ix_on(t585, t0);
																																								let t588 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t587, 280);
																																								let t589 = t588 + splat64(38u64.wrapping_mul(4u64));
																																								let t590 = lda_u32(t589, t585);
																																								let t591 = x2 + splat64(16u64);
																																								let t592: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																								let t593 = ldj_u64(|j| (t592[j] as *const u8) as *const u8);
																																								let t594 = shr64(t593, 32u64 as u32);
																																								let t595: R<2> = lo(t594);
																																								let t596 = ceq_r(t590, t595);
																																								let mut t597 = Z4;
																																								let t598 = t585 & t596;
																																								let t599 = t585 & !t596;
																																								if any(&t598) {
																																									let t600 = ix_on(t598, t0);
																																									let t601 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t600, 280);
																																									let t602 = ix_on(t598, t0);
																																									let t603 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t602, 280);
																																									let t604 = t603 + splat64(39u64.wrapping_mul(4u64));
																																									let t605 = lda_u32(t604, t598);
																																									let t606: R<2> = lo(t605);
																																									let t607 = t601 - cat_w(t606, Z2);
																																									t597 = bsl_w(t598, t607, t597);
																																								}
																																								if any(&t599) {
																																									let t608 = ix_on(t599, t0);
																																									let t609 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t608, 280);
																																									let t610 = t609 + splat64(38u64.wrapping_mul(4u64));
																																									let t611 = lda_u32(t610, t599);
																																									let t612 = ceq_r(t611, t41);
																																									let mut t613 = Z4;
																																									let t614 = t599 & t612;
																																									let t615 = t599 & !t612;
																																									{
																																										let t616 = splat64(0u64);
																																										t613 = bsl_w(t614, t616, t613);
																																									}
																																									{
																																										let t617 = splat64(0u64);
																																										t613 = bsl_w(t615, t617, t613);
																																									}
																																									t597 = bsl_w(t599, t613, t597);
																																								}
																																								t583 = bsl_w(t585, t597, t583);
																																							}
																																							t567 = bsl_w(t569, t583, t567);
																																						}
																																						t553 = bsl_w(t555, t567, t553);
																																					}
																																					t537 = bsl_w(t539, t553, t537);
																																				}
																																				t523 = bsl_w(t525, t537, t523);
																																			}
																																			t507 = bsl_w(t509, t523, t507);
																																		}
																																		t493 = bsl_w(t495, t507, t493);
																																	}
																																	t477 = bsl_w(t479, t493, t477);
																																}
																																t463 = bsl_w(t465, t477, t463);
																															}
																															t447 = bsl_w(t449, t463, t447);
																														}
																														t433 = bsl_w(t435, t447, t433);
																													}
																													t417 = bsl_w(t419, t433, t417);
																												}
																												t403 = bsl_w(t405, t417, t403);
																											}
																											t387 = bsl_w(t389, t403, t387);
																										}
																										t373 = bsl_w(t375, t387, t373);
																									}
																									t357 = bsl_w(t359, t373, t357);
																								}
																								t343 = bsl_w(t345, t357, t343);
																							}
																							t327 = bsl_w(t329, t343, t327);
																						}
																						t313 = bsl_w(t315, t327, t313);
																					}
																					t297 = bsl_w(t299, t313, t297);
																				}
																				t283 = bsl_w(t285, t297, t283);
																			}
																			t267 = bsl_w(t269, t283, t267);
																		}
																		t253 = bsl_w(t255, t267, t253);
																	}
																	t237 = bsl_w(t239, t253, t237);
																}
																t223 = bsl_w(t225, t237, t223);
															}
															t207 = bsl_w(t209, t223, t207);
														}
														t193 = bsl_w(t195, t207, t193);
													}
													t177 = bsl_w(t179, t193, t177);
												}
												t163 = bsl_w(t165, t177, t163);
											}
											t147 = bsl_w(t149, t163, t147);
										}
										t133 = bsl_w(t135, t147, t133);
									}
									t117 = bsl_w(t119, t133, t117);
								}
								t103 = bsl_w(t105, t117, t103);
							}
							t87 = bsl_w(t89, t103, t87);
						}
						t73 = bsl_w(t75, t87, t73);
					}
					t57 = bsl_w(t59, t73, t57);
				}
				t43 = bsl_w(t45, t57, t43);
			}
			t26 = bsl_w(t28, t43, t26);
		}
		let t618 = x2 + splat64(16u64);
		let t619: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t620 = ldj_u64(|j| (t619[j] as *const u8) as *const u8);
		let t621: R<2> = lo(t620);
		let t622: R<2> = lo(t621);
		let t623 = t26 + cat_w(t622, Z2);
		let t624 = t623 + splat64(320u64);
		res = bsl_w(live, t624, res);
		live = live & !live;
	}
	res
}

/// `rr_first`.
pub(super) unsafe fn i93f88ec53a05a7f5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	res = i2639157e6598483b(l, lid0, live, t1, t2, t4, x1);
	return res;
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i947e52940627b81b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let mut x40: u32 = 0;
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
	let t20 = i2c6ada84f6583d69(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t21 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t22 = i53667d1c4fe1f209(l, lid0, splat(u32::MAX), t19, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t20.as_ptr() as *const u32).read_unaligned().wrapping_mul(t21));
	ifede51d5059ed8e4(l, lid0, t18.as_ptr(), x39, x30, x31, arg29, arg5);
	i5280dd006e654746(l, lid0, t18.as_ptr(), t22.as_ptr(), x30, x31, arg29_x28);
}

/// `cache_col`.
#[inline]
pub(super) unsafe fn i94d9672ba2518313(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `merge_seal_items_inner`.
pub(super) unsafe fn i94ea769a6d1265a7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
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
							let t23 = i927230ba21d3190b(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i927230ba21d3190b(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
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

/// `text_unicode`.
pub(super) unsafe fn i950209009d5215f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1 as *const u32).read_unaligned();
	let mut t0: bool = x2 < a0;
	if t0 {
		t0 = ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as i32) == 123i32;
	}
	if t0 {
		x3 = x2.wrapping_add(1u32);
		x4 = x3;
		loop {
			let mut t1: bool = x4 < a0;
			if t1 {
				t1 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
			}
			if !t1 { break; }
			let t2 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t3: u32;
		if ((x4) < (a0)) {
			t3 = x4.wrapping_add(1u32);
		} else {
			t3 = x4;
		}
		x5 = t3;
	} else {
		x3 = x2;
		let t4 = i4d6d972c4caa7c28(l, lid0, live, a1, x2, a0, 4u32);
		x5 = t4;
		x4 = t4;
		if ((x4) == (4294967295u32)) {
			res = 4294967295u32;
			return res;
		}
	}
	x6 = i9a2495a57453add1(l, lid0, live, a1, x3, x4);
	(x1 as *mut u32).write_unaligned(x5);
	if ((x6) == (4294967295u32)) {
		res = 4294967295u32;
		return res;
	}
	let mut t5: bool = x6 >= 55296u32;
	if t5 {
		t5 = x6 < 56320u32;
	}
	let mut t6: bool = t5;
	if t6 {
		t6 = x5.wrapping_add(1u32) < a0;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = ((a1.wrapping_add((x5 as u64) as usize) as *const u8).read_unaligned() as i32) == 92i32;
	}
	let mut t8: bool = t7;
	if t8 {
		t8 = ((a1.wrapping_add((x5.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as i32) == 117i32;
	}
	if t8 {
		x7 = i4d6d972c4caa7c28(l, lid0, live, a1, x5.wrapping_add(2u32), a0, 4u32);
		let t9: u32;
		if ((x7) == (4294967295u32)) {
			t9 = 4294967295u32;
		} else {
			t9 = i9a2495a57453add1(l, lid0, live, a1, x5.wrapping_add(2u32), x7);
		}
		x8 = t9;
		let mut t10: bool = x8 >= 56320u32;
		if t10 {
			t10 = x8 < 57344u32;
		}
		if t10 {
			(x1 as *mut u32).write_unaligned(x7);
			res = 65536u32.wrapping_add(x6.wrapping_sub(55296u32).wrapping_shl(10u32 as u32)).wrapping_add(x8.wrapping_sub(56320u32));
			return res;
		}
	}
	let t11 = i7a843731b7f7d17b(l, lid0, live, x6);
	let t12: u32;
	if t11 {
		t12 = x6;
	} else {
		t12 = 4294967295u32;
	}
	res = t12;
	return res;
}

/// `cache_sizes`.
pub(super) unsafe fn i9555d3234c65c3ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res = Z2;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i4aeee474343c4bce(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn i955fa142e7515784(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z2;
	let t3 = cne_r(t1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x2, t4);
	}
	{
		t4 = bsl_r(t6, x3, t4);
	}
	res = t4;
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn i958082dde5b34fc0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = i71ceda5bf5278232(l, lid0, live, x0, x3, x4);
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	res = x6;
	return res;
}

/// `ukl_sg_min_native`.
#[inline]
pub(super) unsafe fn i9587f3e8e66a8949(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let mut t2: u32 = u32::MAX;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.min(x); } }
	res = t2 as u32;
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn i95b8bc0496d49530(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `merge_ranges_items_n`.
pub(super) unsafe fn i95c857ad16980eb2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t6 = i2c6ada84f6583d69(l, lid0, live, t0.as_ptr());
		let t7 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t5.wrapping_add(8u32), (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i95d11ebba517394f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie7b95af18d82bb18(l, lid0, live, x0, x1, x2, x3);
	res = iecd6c8dbb72a7eea(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i95e2ee5364a4ade7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x4, mut x6, mut x7, mut x13] = [Z2; 4];
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x4 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x5 = i1692ac342e8f8e2b(l, lid0, live, x0, x1, x2, x4);
	let t0 = splat(8u32);
	x6 = x4 * t0;
	x7 = x3 - x6;
	let t1 = Z2;
	let t2 = ceq_r(x7, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x5);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let mut t10 = [0u32; 8];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i3d6f3930dbcfe757(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, 1u32);
				t10[j] = t12;
			}
			t5 = regs2(t10);
		} else {
			t5 = i864320281444e15c(l, lid0, live, x0, x1, x2, 1u32);
		}
		let t13 = splat(1u32);
		let t14 = ceq_r(t5, t13);
		let t15 = live & t14;
		if any(&t15) {
			let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t17: R<2>;
			let t18 = bits(&t15);
			if t18.count_ones() <= 2 {
				let t19 = words4(x0);
				let t20 = words4(x1);
				let t21 = words4(x2);
				let t22 = words2(t16);
				let mut t23 = [0u32; 8];
				let mut t24 = t18;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ic59eacecd82bc9f8(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, 2u32, t22[j]);
					t23[j] = t25;
				}
				t17 = regs2(t23);
			} else {
				t17 = i14116ef121f82bb6(l, lid0, t15, x0, x1, x2, 2u32, t16);
			}
			let t26 = splat(1023u32);
			let t27 = x6 & t26;
			let t28: R<4>;
			let t29 = bits(&t15);
			if t29.count_ones() <= 2 {
				let t30 = words4(x0);
				let t31 = words4(x1);
				let t32 = words4(x2);
				let t33 = words2(t17);
				let t34 = words2(t27);
				let mut t35 = [0u32; 16];
				let mut t36 = t29;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i71b2f3d6b55c0469(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], t34[j], 8u32);
					let t38: u64 = t37;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t28 = regs4(t35);
			} else {
				t28 = ia0369f4d806c44ec(l, lid0, t15, x0, x1, x2, t17, t27, 8u32);
			}
			x8 = t28;
			let t39 = splat(7u32);
			let t40 = t39 - x7;
			let t41 = t40 * t0;
			let t42: R<2> = lo(t41);
			let t43 = shrv64(splat64(!0u64), t42);
			x9 = t43 & splat64(!255u64);
			x8 = x8 & x9;
			x10 = R(core::array::from_fn(|r| vmvnq_u32(x8[r])));
			let t44 = x10 & splat64(9187201950435737471u64);
			let t45 = t44 + splat64(9187201950435737471u64);
			let t46 = t45 | x10;
			let t47 = !t46;
			x11 = t47 & splat64(9259542123273814144u64);
			let t48 = x11 & x9;
			let t49 = eq64(t48, splat64(0u64));
			let t50 = t15 & t49;
			if any(&t50) {
				let t51 = x8 & splat64(71777214294589695u64);
				let t52 = shr64(x8, 8u64 as u32);
				let t53 = t52 & splat64(71777214294589695u64);
				let t54 = t51 + t53;
				x8 = bsl_w(t50, t54, x8);
				let t55 = x8 & splat64(281470681808895u64);
				let t56 = shr64(x8, 16u64 as u32);
				let t57 = t56 & splat64(281470681808895u64);
				let t58 = t55 + t57;
				x8 = bsl_w(t50, t58, x8);
				let t59 = splat(4294967295u32);
				let t60 = lo(x8) & t59;
				let t61 = shr64(x8, 32u64 as u32);
				let t62 = cat_w(t60, Z2) + t61;
				x8 = bsl_w(t50, t62, x8);
				let t63 = x5 + x8;
				let t64: R<2> = lo(t63);
				res = bsl_r(t50, t64, res);
				live = live & !t50;
			}
		}
		if any(&live) {
			x12 = x5;
			x13 = x6 + t13;
			let mut t65 = live;
			loop {
				let t66 = cle_r(x13, x3);
				t65 = t65 & t66;
				if !any(&t65) { break; }
				let t67: R<4>;
				let t68 = bits(&t65);
				if t68.count_ones() <= 2 {
					let t69 = words4(x0);
					let t70 = words4(x1);
					let t71 = words4(x2);
					let t72 = words2(x13);
					let mut t73 = [0u32; 16];
					let mut t74 = t68;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = i442c870427b4af79(l, lid0, splat(u32::MAX), ((t69[8 + j] as u64) << 32 | t69[j] as u64) as usize as *const u8, ((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, 1u32, t72[j]);
						t73[j] = vgetq_lane_u32::<0>(t75[0]);
						t73[8 + j] = vgetq_lane_u32::<0>(t75[2]);
					}
					t67 = regs4(t73);
				} else {
					t67 = if7b868166a4bf16b(l, lid0, t65, x0, x1, x2, 1u32, x13);
				}
				let t76 = x12 + t67;
				x12 = bsl_w(t65, t76, x12);
				let t77 = t65 & live;
				let t78 = x13 + t13;
				let t79 = x13;
				x13 = t78;
			}
			let t80: R<2> = lo(x12);
			res = bsl_r(live, t80, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_passes_again_inner`.
pub(super) unsafe fn i961f9ea3382cf1eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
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
			't5: loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't6: {
					x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t7 = t8;
					}
					let t13 = t7 & live;
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							if86a1b14a932516f(l, lid0, x30, x3, 0u32);
						}
						break 't6;
					}
					let t16: R<2>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t22: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i8b50d0a578d5bbc1(l, lid0, t0.as_ptr(), t20, t21, x3, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = regs2(t18);
					x32 = t16;
					let mut t25 = Z2;
					let t26 = live & x32;
					let t27 = live & !x32;
					{
						let t28 = splat(1u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						t25 = bsl_r(t27, t2, t25);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t25)[j]);
					}
					let t30 = x32 & live;
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z2;
					let t32 = live & x32;
					let t33 = live & !x32;
					if any(&t32) {
						let t34: R<2>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t40: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i09a45ce095073dde(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, x3, t40, t41);
								t36[j] = t42;
							}
							t34 = regs2(t36);
						} else {
							let t43: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t45: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i09a45ce095073dde(l, lid0, t32, t0.as_ptr(), t43, t44, x3, t45, t46);
							t34 = splat(t47);
						}
						t31 = bsl_r(t32, t34, t31);
					}
					{
						t31 = bsl_r(t33, t2, t31);
					}
					let t48 = bits(&live);
					let t49 = words2(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						if86a1b14a932516f(l, lid0, x30, x3, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `rr_of`.
pub(super) unsafe fn i965ca4faaf444174(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: *const u8) -> [[u8; 168]; 8] {
	let mut x6 = [[0u8; 168]; 8];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words2(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words2(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x5 as usize as u64);
	let t7 = words2(t1);
	stj_u64(live, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t8 = x4 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t9 = lda_u32(t8, live);
		let t10 = words2(t1);
		stj_u32(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t10[j] as usize * 168));
		let t11 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i96c7a712aecce714(l: &Launch, lid0: u32, x0: R<4>, x1: u32, x2: u32, arg29_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i149db4536e109112(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<2> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg29_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<2> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg29_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t12)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg29_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg29_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = words4(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `text_byte`.
pub(super) unsafe fn i97291f4873bd2fba(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 40);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11: *const u8 = (x0b.wrapping_add(24u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t12: *const u8 = (x0b.wrapping_add(28u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t13 = i025a941ee5b8aeb6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t11, t12);
				t9[j] = t13;
			}
			t7 = regs2(t9);
		} else {
			t7 = i8085fc318a6d94b6(l, lid0, t6, x0b, x0i, x0b.wrapping_add(24u64 as usize), x0i, x0b.wrapping_add(28u64 as usize), x0i);
		}
		let t14 = words2(t0);
		stj_u32(t6, t7, |j| (x0b.wrapping_add(32u64 as usize) as *mut u8).add(t14[j] as usize * 40));
		let t15 = Z2;
		let t16 = words2(t0);
		stj_u32(t6, t15, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t16[j] as usize * 40));
		let t17 = ix_on(t6, t0);
		let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 40);
		let t19 = ceq_r(t18, t15);
		let t20 = t6 & t19;
		{
			let t21 = splat((-1i32) as u32);
			res = bsl_r(t20, t21, res);
			live = live & !t20;
		}
		let t22 = t6 & live;
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t23, 40);
			let t25 = splat(4294967295u32);
			let t26 = ceq_r(t24, t25);
			let t27 = t22 & t26;
			{
				let t28 = splat((-2i32) as u32);
				res = bsl_r(t27, t28, res);
				live = live & !t27;
			}
		}
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t31, 40);
		let t33 = t32;
		let t34 = splat(1u32);
		let t35 = t32 + t34;
		let t36 = words2(t0);
		stj_u32(live, t35, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t36[j] as usize * 40));
		let t37 = splat(8u32);
		let t38 = t37 * t33;
		let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t30[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[r], vdupq_n_u32(31)))))));
		let t40 = splat(255u32);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i97348af07b272111(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ie7b4ae4fdeeb7ad3(l, lid0, live, x0, x1, x2);
	let t1 = ie255ca3db77b3c51(l, lid0, live, x0, t0);
	res = idbe9467dddd04711(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `clif_f17_length`.
pub(super) unsafe fn i976787e9c156bf71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = iad3cc44ffa25869a(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	let t1: R<2> = lo(t0);
	let t2: R<2> = lo(x4);
	res = i7c8c25b5ad41d395(l, lid0, live, x0, x1, x2, t1, t2, 2u32, 3u32, x3);
	return res;
}

/// `claim`.
pub(super) unsafe fn i9768c76b245be2e4(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x5 + x3;
		let t3 = splat(1u32);
		let t4 = t2 - t3;
		let t5 = x3 - t3;
		let t6 = !t5;
		x6 = t4 & t6;
		let t7: R<2> = lo(x6);
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t7, Z2) + cat_w(t8, Z2);
		let t10 = i232d6db3e563b71e(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = x6 + x2;
			let t16 = splat64(x4 as usize as u64);
			x7 = ife9d57c6dc79fc4e(l, lid0, t14, t16, x5, t15);
			let t17 = ceq_r(x7, x5);
			let t18 = t14 & t17;
			{
				res = bsl_r(t18, x6, res);
				live = live & !t18;
			}
			let t19 = t14 & live;
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `scan_gather`.
pub(super) unsafe fn i97a1205cd4a2ef1d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg29: *const u8) -> u64 {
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
	x10 = i1f18baabe789c972(l, lid0, live, t0, x6, arg29);
	x11 = i1f18baabe789c972(l, lid0, live, x3, x6, arg29);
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
					let t11 = i312d29e09f40eaba(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t9);
			} else {
				t6 = i85534e162483080e(l, lid0, t4, x0, x1, x2, t2);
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
		let t17 = i44a0ad7e9764c1b8(l, lid0, live, t12, x6, x7, arg29);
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
		x15 = i994f3eb67a515e2c(l, lid0, live, t35, x6, x7, arg29);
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
		x10 = i1f18baabe789c972(l, lid0, live, t41, x6, arg29);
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
		x9 = i1f18baabe789c972(l, lid0, live, t46, x6, arg29);
	}
	i07563fa947a53de0(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn i981c08d6b58cfadc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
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
							let t23 = i65607c424bde49e7(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i65607c424bde49e7(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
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

/// `sk_end_few`.
pub(super) unsafe fn i9866f797392ef62c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ica40f2af5d38ade3(l, lid0, live, x1);
	x6 = ica40f2af5d38ade3(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1 = x5 & t0;
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = t1 & t3;
		let t4 = live & x6;
		let mut t5: R<2> = x6;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i19fcaa672e9c3893(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15 = live & x5;
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = words4(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<2> = lo(t20);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words2(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<2>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = words4(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ie951e060103e5fb2(l, lid0, x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = regs2(t28);
		} else {
			t25 = i2aa2da3c20e2ba1b(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31 = live & !x5;
	if any(&t31) {
		let t32 = t31 & x6;
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id84be3b65dfadb76(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i86f4914f715e4109(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<2>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = words4(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i85173e0093e400bd(l, lid0, x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = regs2(t45);
			} else {
				t42 = i7d46a77c76a00f34(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48 = t31 & !x6;
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i7d8b1704d682291d(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = words4(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				ia05117e733b86a7c(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i994006b7f41d1245(l, lid0, t48, x0);
			}
		}
	}
}

/// `sk_ranks_made`.
pub(super) unsafe fn i994006b7f41d1245(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = i80c36ebfa4a2e5c8(l, lid0, live, x0, x1);
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(t0);
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `clif_t_mask`.
#[inline]
pub(super) unsafe fn i994290b359c24673(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `ukl_tg_min`.
pub(super) unsafe fn i994f3eb67a515e2c(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg29: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i4a382eaf33a9c0b3(l, lid0, live, x0);
		return res;
	}
	x7 = i4a382eaf33a9c0b3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg29.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg29.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg29.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t9 = words2(x8);
				t9[j] = x8_j as u32;
				x8 = regs2(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12 = clt_r(t10, t11);
		t4 = t4 & t12;
		if !any(&t4) { break; }
		let mut t13: R<2>;
		if all(&t4) {
			let t14 = (arg29 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0)), vld1q_u32(t14.add(4))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg29 as *const u32;
			let mut t17 = Z2;
			let t18 = words2(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19 = clt_r(t13, x8);
		let mut t20 = Z2;
		let t21 = t4 & t19;
		let t22 = t4 & !t19;
		if any(&t21) {
			let mut t23: R<2>;
			if all(&t21) {
				let t24 = (arg29 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0)), vld1q_u32(t24.add(4))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg29 as *const u32;
				let mut t27 = Z2;
				let t28 = words2(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = bsl_r(t21, t23, t20);
		}
		{
			t20 = bsl_r(t22, x8, t20);
		}
		x8 = bsl_r(t4, t20, x8);
		let t29 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i4a382eaf33a9c0b3(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn i99da79998611ed9f(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).leading_zeros() as u64) as u32;
	return res;
}

/// `src_of`.
pub(super) unsafe fn i99fb3ac0f42751bf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 208] {
	let mut x4 = [0u8; 208];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x4.as_mut_ptr() as *const u8) as *mut u8, 176); }
	if x3 {
		let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(t0);
		((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned().wrapping_add(344usize));
		((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned((x2 as *const u32).read_unaligned());
		let t1: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned();
		let t2 = ib982d6185cf64269(l, lid0, live, t1);
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(t2);
		((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(4294967295u32);
		((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(0u32);
		res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(x5_4);
	((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned(x5_8);
	let t3 = if229e26828adcf7e(l, lid0, live, x0, x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(t3.wrapping_add(424usize));
	((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(0u32);
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t4 = ie255ca3db77b3c51(l, lid0, live, x0, x6);
		let t5 = i8546fc99ad1db293(l, lid0, live, t4.as_ptr());
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *const u32).read_unaligned().wrapping_add((t4.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t4.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t5)));
		x6 = (t4.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn i99ff130c1a60e172(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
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
							let t23 = i2f9a09e38cacdfc2(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i2f9a09e38cacdfc2(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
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

