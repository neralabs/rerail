//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a3ce3082dfbac39(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 208);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vorrq_u32(t9[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(t13[0], live[0])]);
	if any(&t14) {
		res = splat64(0u64);
		return res;
	}
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t15, 208);
	let t17 = t16 + splat64(0u64.wrapping_mul(4u64));
	let t18 = lda_u32(t17, live);
	let t19 = x2 + splat64(16u64);
	let t20: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
	let t21 = ldj_u64(|j| (t20[j] as *const u8) as *const u8);
	let t22 = shr64(t21, 32u64 as u32);
	let t23: R<1> = R([t22[0]]);
	let t24: R<1> = R([vceqq_u32(t18[0], t23[0])]);
	let mut t25 = Z2;
	let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
	let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
	if any(&t26) {
		let t28 = ix_on(t26, t0);
		let t29 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t28, 208);
		let t30 = ix_on(t26, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t30, 208);
		let t32 = t31 + splat64(1u64.wrapping_mul(4u64));
		let t33 = lda_u32(t32, t26);
		let t34: R<1> = R([t33[0]]);
		let t35 = t29 - cat_w(t34, Z1);
		t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t35[r], t25[r])));
	}
	if any(&t27) {
		let t36 = ix_on(t27, t0);
		let t37 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t36, 208);
		let t38 = t37 + splat64(0u64.wrapping_mul(4u64));
		let t39 = lda_u32(t38, t27);
		let t40 = Z1;
		let t41: R<1> = R([vceqq_u32(t39[0], t40[0])]);
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(t27[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(t27[0], t41[0])]);
		{
			let t45 = splat64(0u64);
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		if any(&t44) {
			let t46 = ix_on(t44, t0);
			let t47 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t46, 208);
			let t48 = t47 + splat64(2u64.wrapping_mul(4u64));
			let t49 = lda_u32(t48, t44);
			let t50 = x2 + splat64(16u64);
			let t51: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
			let t52 = ldj_u64(|j| (t51[j] as *const u8) as *const u8);
			let t53 = shr64(t52, 32u64 as u32);
			let t54: R<1> = R([t53[0]]);
			let t55: R<1> = R([vceqq_u32(t49[0], t54[0])]);
			let mut t56 = Z2;
			let t57: R<1> = R([vandq_u32(t44[0], t55[0])]);
			let t58: R<1> = R([vbicq_u32(t44[0], t55[0])]);
			if any(&t57) {
				let t59 = ix_on(t57, t0);
				let t60 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t59, 208);
				let t61 = ix_on(t57, t0);
				let t62 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t61, 208);
				let t63 = t62 + splat64(3u64.wrapping_mul(4u64));
				let t64 = lda_u32(t63, t57);
				let t65: R<1> = R([t64[0]]);
				let t66 = t60 - cat_w(t65, Z1);
				t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t66[r], t56[r])));
			}
			if any(&t58) {
				let t67 = ix_on(t58, t0);
				let t68 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t67, 208);
				let t69 = t68 + splat64(2u64.wrapping_mul(4u64));
				let t70 = lda_u32(t69, t58);
				let t71: R<1> = R([vceqq_u32(t70[0], t40[0])]);
				let mut t72 = Z2;
				let t73: R<1> = R([vandq_u32(t58[0], t71[0])]);
				let t74: R<1> = R([vbicq_u32(t58[0], t71[0])]);
				{
					let t75 = splat64(0u64);
					t72 = R(core::array::from_fn(|r| vbslq_u32(t73[0], t75[r], t72[r])));
				}
				if any(&t74) {
					let t76 = ix_on(t74, t0);
					let t77 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t76, 208);
					let t78 = t77 + splat64(4u64.wrapping_mul(4u64));
					let t79 = lda_u32(t78, t74);
					let t80 = x2 + splat64(16u64);
					let t81: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
					let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
					let t83 = shr64(t82, 32u64 as u32);
					let t84: R<1> = R([t83[0]]);
					let t85: R<1> = R([vceqq_u32(t79[0], t84[0])]);
					let mut t86 = Z2;
					let t87: R<1> = R([vandq_u32(t74[0], t85[0])]);
					let t88: R<1> = R([vbicq_u32(t74[0], t85[0])]);
					if any(&t87) {
						let t89 = ix_on(t87, t0);
						let t90 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t89, 208);
						let t91 = ix_on(t87, t0);
						let t92 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t91, 208);
						let t93 = t92 + splat64(5u64.wrapping_mul(4u64));
						let t94 = lda_u32(t93, t87);
						let t95: R<1> = R([t94[0]]);
						let t96 = t90 - cat_w(t95, Z1);
						t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], t96[r], t86[r])));
					}
					if any(&t88) {
						let t97 = ix_on(t88, t0);
						let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t97, 208);
						let t99 = t98 + splat64(4u64.wrapping_mul(4u64));
						let t100 = lda_u32(t99, t88);
						let t101: R<1> = R([vceqq_u32(t100[0], t40[0])]);
						let mut t102 = Z2;
						let t103: R<1> = R([vandq_u32(t88[0], t101[0])]);
						let t104: R<1> = R([vbicq_u32(t88[0], t101[0])]);
						{
							let t105 = splat64(0u64);
							t102 = R(core::array::from_fn(|r| vbslq_u32(t103[0], t105[r], t102[r])));
						}
						if any(&t104) {
							let t106 = ix_on(t104, t0);
							let t107 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t106, 208);
							let t108 = t107 + splat64(6u64.wrapping_mul(4u64));
							let t109 = lda_u32(t108, t104);
							let t110 = x2 + splat64(16u64);
							let t111: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
							let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
							let t113 = shr64(t112, 32u64 as u32);
							let t114: R<1> = R([t113[0]]);
							let t115: R<1> = R([vceqq_u32(t109[0], t114[0])]);
							let mut t116 = Z2;
							let t117: R<1> = R([vandq_u32(t104[0], t115[0])]);
							let t118: R<1> = R([vbicq_u32(t104[0], t115[0])]);
							if any(&t117) {
								let t119 = ix_on(t117, t0);
								let t120 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t119, 208);
								let t121 = ix_on(t117, t0);
								let t122 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t121, 208);
								let t123 = t122 + splat64(7u64.wrapping_mul(4u64));
								let t124 = lda_u32(t123, t117);
								let t125: R<1> = R([t124[0]]);
								let t126 = t120 - cat_w(t125, Z1);
								t116 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t126[r], t116[r])));
							}
							if any(&t118) {
								let t127 = ix_on(t118, t0);
								let t128 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t127, 208);
								let t129 = t128 + splat64(6u64.wrapping_mul(4u64));
								let t130 = lda_u32(t129, t118);
								let t131: R<1> = R([vceqq_u32(t130[0], t40[0])]);
								let mut t132 = Z2;
								let t133: R<1> = R([vandq_u32(t118[0], t131[0])]);
								let t134: R<1> = R([vbicq_u32(t118[0], t131[0])]);
								{
									let t135 = splat64(0u64);
									t132 = R(core::array::from_fn(|r| vbslq_u32(t133[0], t135[r], t132[r])));
								}
								if any(&t134) {
									let t136 = ix_on(t134, t0);
									let t137 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t136, 208);
									let t138 = t137 + splat64(8u64.wrapping_mul(4u64));
									let t139 = lda_u32(t138, t134);
									let t140 = x2 + splat64(16u64);
									let t141: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
									let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
									let t143 = shr64(t142, 32u64 as u32);
									let t144: R<1> = R([t143[0]]);
									let t145: R<1> = R([vceqq_u32(t139[0], t144[0])]);
									let mut t146 = Z2;
									let t147: R<1> = R([vandq_u32(t134[0], t145[0])]);
									let t148: R<1> = R([vbicq_u32(t134[0], t145[0])]);
									if any(&t147) {
										let t149 = ix_on(t147, t0);
										let t150 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t149, 208);
										let t151 = ix_on(t147, t0);
										let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t151, 208);
										let t153 = t152 + splat64(9u64.wrapping_mul(4u64));
										let t154 = lda_u32(t153, t147);
										let t155: R<1> = R([t154[0]]);
										let t156 = t150 - cat_w(t155, Z1);
										t146 = R(core::array::from_fn(|r| vbslq_u32(t147[0], t156[r], t146[r])));
									}
									if any(&t148) {
										let t157 = ix_on(t148, t0);
										let t158 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t157, 208);
										let t159 = t158 + splat64(8u64.wrapping_mul(4u64));
										let t160 = lda_u32(t159, t148);
										let t161: R<1> = R([vceqq_u32(t160[0], t40[0])]);
										let mut t162 = Z2;
										let t163: R<1> = R([vandq_u32(t148[0], t161[0])]);
										let t164: R<1> = R([vbicq_u32(t148[0], t161[0])]);
										{
											let t165 = splat64(0u64);
											t162 = R(core::array::from_fn(|r| vbslq_u32(t163[0], t165[r], t162[r])));
										}
										if any(&t164) {
											let t166 = ix_on(t164, t0);
											let t167 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t166, 208);
											let t168 = t167 + splat64(10u64.wrapping_mul(4u64));
											let t169 = lda_u32(t168, t164);
											let t170 = x2 + splat64(16u64);
											let t171: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
											let t172 = ldj_u64(|j| (t171[j] as *const u8) as *const u8);
											let t173 = shr64(t172, 32u64 as u32);
											let t174: R<1> = R([t173[0]]);
											let t175: R<1> = R([vceqq_u32(t169[0], t174[0])]);
											let mut t176 = Z2;
											let t177: R<1> = R([vandq_u32(t164[0], t175[0])]);
											let t178: R<1> = R([vbicq_u32(t164[0], t175[0])]);
											if any(&t177) {
												let t179 = ix_on(t177, t0);
												let t180 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t179, 208);
												let t181 = ix_on(t177, t0);
												let t182 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t181, 208);
												let t183 = t182 + splat64(11u64.wrapping_mul(4u64));
												let t184 = lda_u32(t183, t177);
												let t185: R<1> = R([t184[0]]);
												let t186 = t180 - cat_w(t185, Z1);
												t176 = R(core::array::from_fn(|r| vbslq_u32(t177[0], t186[r], t176[r])));
											}
											if any(&t178) {
												let t187 = ix_on(t178, t0);
												let t188 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t187, 208);
												let t189 = t188 + splat64(10u64.wrapping_mul(4u64));
												let t190 = lda_u32(t189, t178);
												let t191: R<1> = R([vceqq_u32(t190[0], t40[0])]);
												let mut t192 = Z2;
												let t193: R<1> = R([vandq_u32(t178[0], t191[0])]);
												let t194: R<1> = R([vbicq_u32(t178[0], t191[0])]);
												{
													let t195 = splat64(0u64);
													t192 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t195[r], t192[r])));
												}
												if any(&t194) {
													let t196 = ix_on(t194, t0);
													let t197 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t196, 208);
													let t198 = t197 + splat64(12u64.wrapping_mul(4u64));
													let t199 = lda_u32(t198, t194);
													let t200 = x2 + splat64(16u64);
													let t201: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
													let t202 = ldj_u64(|j| (t201[j] as *const u8) as *const u8);
													let t203 = shr64(t202, 32u64 as u32);
													let t204: R<1> = R([t203[0]]);
													let t205: R<1> = R([vceqq_u32(t199[0], t204[0])]);
													let mut t206 = Z2;
													let t207: R<1> = R([vandq_u32(t194[0], t205[0])]);
													let t208: R<1> = R([vbicq_u32(t194[0], t205[0])]);
													if any(&t207) {
														let t209 = ix_on(t207, t0);
														let t210 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t209, 208);
														let t211 = ix_on(t207, t0);
														let t212 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t211, 208);
														let t213 = t212 + splat64(13u64.wrapping_mul(4u64));
														let t214 = lda_u32(t213, t207);
														let t215: R<1> = R([t214[0]]);
														let t216 = t210 - cat_w(t215, Z1);
														t206 = R(core::array::from_fn(|r| vbslq_u32(t207[0], t216[r], t206[r])));
													}
													if any(&t208) {
														let t217 = ix_on(t208, t0);
														let t218 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t217, 208);
														let t219 = t218 + splat64(12u64.wrapping_mul(4u64));
														let t220 = lda_u32(t219, t208);
														let t221: R<1> = R([vceqq_u32(t220[0], t40[0])]);
														let mut t222 = Z2;
														let t223: R<1> = R([vandq_u32(t208[0], t221[0])]);
														let t224: R<1> = R([vbicq_u32(t208[0], t221[0])]);
														{
															let t225 = splat64(0u64);
															t222 = R(core::array::from_fn(|r| vbslq_u32(t223[0], t225[r], t222[r])));
														}
														if any(&t224) {
															let t226 = ix_on(t224, t0);
															let t227 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t226, 208);
															let t228 = t227 + splat64(14u64.wrapping_mul(4u64));
															let t229 = lda_u32(t228, t224);
															let t230 = x2 + splat64(16u64);
															let t231: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
															let t232 = ldj_u64(|j| (t231[j] as *const u8) as *const u8);
															let t233 = shr64(t232, 32u64 as u32);
															let t234: R<1> = R([t233[0]]);
															let t235: R<1> = R([vceqq_u32(t229[0], t234[0])]);
															let mut t236 = Z2;
															let t237: R<1> = R([vandq_u32(t224[0], t235[0])]);
															let t238: R<1> = R([vbicq_u32(t224[0], t235[0])]);
															if any(&t237) {
																let t239 = ix_on(t237, t0);
																let t240 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t239, 208);
																let t241 = ix_on(t237, t0);
																let t242 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t241, 208);
																let t243 = t242 + splat64(15u64.wrapping_mul(4u64));
																let t244 = lda_u32(t243, t237);
																let t245: R<1> = R([t244[0]]);
																let t246 = t240 - cat_w(t245, Z1);
																t236 = R(core::array::from_fn(|r| vbslq_u32(t237[0], t246[r], t236[r])));
															}
															if any(&t238) {
																let t247 = ix_on(t238, t0);
																let t248 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t247, 208);
																let t249 = t248 + splat64(14u64.wrapping_mul(4u64));
																let t250 = lda_u32(t249, t238);
																let t251: R<1> = R([vceqq_u32(t250[0], t40[0])]);
																let mut t252 = Z2;
																let t253: R<1> = R([vandq_u32(t238[0], t251[0])]);
																let t254: R<1> = R([vbicq_u32(t238[0], t251[0])]);
																{
																	let t255 = splat64(0u64);
																	t252 = R(core::array::from_fn(|r| vbslq_u32(t253[0], t255[r], t252[r])));
																}
																if any(&t254) {
																	let t256 = ix_on(t254, t0);
																	let t257 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t256, 208);
																	let t258 = t257 + splat64(16u64.wrapping_mul(4u64));
																	let t259 = lda_u32(t258, t254);
																	let t260 = x2 + splat64(16u64);
																	let t261: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																	let t262 = ldj_u64(|j| (t261[j] as *const u8) as *const u8);
																	let t263 = shr64(t262, 32u64 as u32);
																	let t264: R<1> = R([t263[0]]);
																	let t265: R<1> = R([vceqq_u32(t259[0], t264[0])]);
																	let mut t266 = Z2;
																	let t267: R<1> = R([vandq_u32(t254[0], t265[0])]);
																	let t268: R<1> = R([vbicq_u32(t254[0], t265[0])]);
																	if any(&t267) {
																		let t269 = ix_on(t267, t0);
																		let t270 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t269, 208);
																		let t271 = ix_on(t267, t0);
																		let t272 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t271, 208);
																		let t273 = t272 + splat64(17u64.wrapping_mul(4u64));
																		let t274 = lda_u32(t273, t267);
																		let t275: R<1> = R([t274[0]]);
																		let t276 = t270 - cat_w(t275, Z1);
																		t266 = R(core::array::from_fn(|r| vbslq_u32(t267[0], t276[r], t266[r])));
																	}
																	if any(&t268) {
																		let t277 = ix_on(t268, t0);
																		let t278 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t277, 208);
																		let t279 = t278 + splat64(16u64.wrapping_mul(4u64));
																		let t280 = lda_u32(t279, t268);
																		let t281: R<1> = R([vceqq_u32(t280[0], t40[0])]);
																		let mut t282 = Z2;
																		let t283: R<1> = R([vandq_u32(t268[0], t281[0])]);
																		let t284: R<1> = R([vbicq_u32(t268[0], t281[0])]);
																		{
																			let t285 = splat64(0u64);
																			t282 = R(core::array::from_fn(|r| vbslq_u32(t283[0], t285[r], t282[r])));
																		}
																		if any(&t284) {
																			let t286 = ix_on(t284, t0);
																			let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t286, 208);
																			let t288 = t287 + splat64(18u64.wrapping_mul(4u64));
																			let t289 = lda_u32(t288, t284);
																			let t290 = x2 + splat64(16u64);
																			let t291: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																			let t292 = ldj_u64(|j| (t291[j] as *const u8) as *const u8);
																			let t293 = shr64(t292, 32u64 as u32);
																			let t294: R<1> = R([t293[0]]);
																			let t295: R<1> = R([vceqq_u32(t289[0], t294[0])]);
																			let mut t296 = Z2;
																			let t297: R<1> = R([vandq_u32(t284[0], t295[0])]);
																			let t298: R<1> = R([vbicq_u32(t284[0], t295[0])]);
																			if any(&t297) {
																				let t299 = ix_on(t297, t0);
																				let t300 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t299, 208);
																				let t301 = ix_on(t297, t0);
																				let t302 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t301, 208);
																				let t303 = t302 + splat64(19u64.wrapping_mul(4u64));
																				let t304 = lda_u32(t303, t297);
																				let t305: R<1> = R([t304[0]]);
																				let t306 = t300 - cat_w(t305, Z1);
																				t296 = R(core::array::from_fn(|r| vbslq_u32(t297[0], t306[r], t296[r])));
																			}
																			if any(&t298) {
																				let t307 = ix_on(t298, t0);
																				let t308 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t307, 208);
																				let t309 = t308 + splat64(18u64.wrapping_mul(4u64));
																				let t310 = lda_u32(t309, t298);
																				let t311: R<1> = R([vceqq_u32(t310[0], t40[0])]);
																				let mut t312 = Z2;
																				let t313: R<1> = R([vandq_u32(t298[0], t311[0])]);
																				let t314: R<1> = R([vbicq_u32(t298[0], t311[0])]);
																				{
																					let t315 = splat64(0u64);
																					t312 = R(core::array::from_fn(|r| vbslq_u32(t313[0], t315[r], t312[r])));
																				}
																				if any(&t314) {
																					let t316 = ix_on(t314, t0);
																					let t317 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t316, 208);
																					let t318 = t317 + splat64(20u64.wrapping_mul(4u64));
																					let t319 = lda_u32(t318, t314);
																					let t320 = x2 + splat64(16u64);
																					let t321: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																					let t322 = ldj_u64(|j| (t321[j] as *const u8) as *const u8);
																					let t323 = shr64(t322, 32u64 as u32);
																					let t324: R<1> = R([t323[0]]);
																					let t325: R<1> = R([vceqq_u32(t319[0], t324[0])]);
																					let mut t326 = Z2;
																					let t327: R<1> = R([vandq_u32(t314[0], t325[0])]);
																					let t328: R<1> = R([vbicq_u32(t314[0], t325[0])]);
																					if any(&t327) {
																						let t329 = ix_on(t327, t0);
																						let t330 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t329, 208);
																						let t331 = ix_on(t327, t0);
																						let t332 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t331, 208);
																						let t333 = t332 + splat64(21u64.wrapping_mul(4u64));
																						let t334 = lda_u32(t333, t327);
																						let t335: R<1> = R([t334[0]]);
																						let t336 = t330 - cat_w(t335, Z1);
																						t326 = R(core::array::from_fn(|r| vbslq_u32(t327[0], t336[r], t326[r])));
																					}
																					if any(&t328) {
																						let t337 = ix_on(t328, t0);
																						let t338 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t337, 208);
																						let t339 = t338 + splat64(20u64.wrapping_mul(4u64));
																						let t340 = lda_u32(t339, t328);
																						let t341: R<1> = R([vceqq_u32(t340[0], t40[0])]);
																						let mut t342 = Z2;
																						let t343: R<1> = R([vandq_u32(t328[0], t341[0])]);
																						let t344: R<1> = R([vbicq_u32(t328[0], t341[0])]);
																						{
																							let t345 = splat64(0u64);
																							t342 = R(core::array::from_fn(|r| vbslq_u32(t343[0], t345[r], t342[r])));
																						}
																						if any(&t344) {
																							let t346 = ix_on(t344, t0);
																							let t347 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t346, 208);
																							let t348 = t347 + splat64(22u64.wrapping_mul(4u64));
																							let t349 = lda_u32(t348, t344);
																							let t350 = x2 + splat64(16u64);
																							let t351: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																							let t352 = ldj_u64(|j| (t351[j] as *const u8) as *const u8);
																							let t353 = shr64(t352, 32u64 as u32);
																							let t354: R<1> = R([t353[0]]);
																							let t355: R<1> = R([vceqq_u32(t349[0], t354[0])]);
																							let mut t356 = Z2;
																							let t357: R<1> = R([vandq_u32(t344[0], t355[0])]);
																							let t358: R<1> = R([vbicq_u32(t344[0], t355[0])]);
																							if any(&t357) {
																								let t359 = ix_on(t357, t0);
																								let t360 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t359, 208);
																								let t361 = ix_on(t357, t0);
																								let t362 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t361, 208);
																								let t363 = t362 + splat64(23u64.wrapping_mul(4u64));
																								let t364 = lda_u32(t363, t357);
																								let t365: R<1> = R([t364[0]]);
																								let t366 = t360 - cat_w(t365, Z1);
																								t356 = R(core::array::from_fn(|r| vbslq_u32(t357[0], t366[r], t356[r])));
																							}
																							if any(&t358) {
																								let t367 = ix_on(t358, t0);
																								let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t367, 208);
																								let t369 = t368 + splat64(22u64.wrapping_mul(4u64));
																								let t370 = lda_u32(t369, t358);
																								let t371: R<1> = R([vceqq_u32(t370[0], t40[0])]);
																								let mut t372 = Z2;
																								let t373: R<1> = R([vandq_u32(t358[0], t371[0])]);
																								let t374: R<1> = R([vbicq_u32(t358[0], t371[0])]);
																								{
																									let t375 = splat64(0u64);
																									t372 = R(core::array::from_fn(|r| vbslq_u32(t373[0], t375[r], t372[r])));
																								}
																								if any(&t374) {
																									let t376 = ix_on(t374, t0);
																									let t377 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t376, 208);
																									let t378 = t377 + splat64(24u64.wrapping_mul(4u64));
																									let t379 = lda_u32(t378, t374);
																									let t380 = x2 + splat64(16u64);
																									let t381: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																									let t382 = ldj_u64(|j| (t381[j] as *const u8) as *const u8);
																									let t383 = shr64(t382, 32u64 as u32);
																									let t384: R<1> = R([t383[0]]);
																									let t385: R<1> = R([vceqq_u32(t379[0], t384[0])]);
																									let mut t386 = Z2;
																									let t387: R<1> = R([vandq_u32(t374[0], t385[0])]);
																									let t388: R<1> = R([vbicq_u32(t374[0], t385[0])]);
																									if any(&t387) {
																										let t389 = ix_on(t387, t0);
																										let t390 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t389, 208);
																										let t391 = ix_on(t387, t0);
																										let t392 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t391, 208);
																										let t393 = t392 + splat64(25u64.wrapping_mul(4u64));
																										let t394 = lda_u32(t393, t387);
																										let t395: R<1> = R([t394[0]]);
																										let t396 = t390 - cat_w(t395, Z1);
																										t386 = R(core::array::from_fn(|r| vbslq_u32(t387[0], t396[r], t386[r])));
																									}
																									if any(&t388) {
																										let t397 = ix_on(t388, t0);
																										let t398 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t397, 208);
																										let t399 = t398 + splat64(24u64.wrapping_mul(4u64));
																										let t400 = lda_u32(t399, t388);
																										let t401: R<1> = R([vceqq_u32(t400[0], t40[0])]);
																										let mut t402 = Z2;
																										let t403: R<1> = R([vandq_u32(t388[0], t401[0])]);
																										let t404: R<1> = R([vbicq_u32(t388[0], t401[0])]);
																										{
																											let t405 = splat64(0u64);
																											t402 = R(core::array::from_fn(|r| vbslq_u32(t403[0], t405[r], t402[r])));
																										}
																										if any(&t404) {
																											let t406 = ix_on(t404, t0);
																											let t407 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t406, 208);
																											let t408 = t407 + splat64(26u64.wrapping_mul(4u64));
																											let t409 = lda_u32(t408, t404);
																											let t410 = x2 + splat64(16u64);
																											let t411: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																											let t412 = ldj_u64(|j| (t411[j] as *const u8) as *const u8);
																											let t413 = shr64(t412, 32u64 as u32);
																											let t414: R<1> = R([t413[0]]);
																											let t415: R<1> = R([vceqq_u32(t409[0], t414[0])]);
																											let mut t416 = Z2;
																											let t417: R<1> = R([vandq_u32(t404[0], t415[0])]);
																											let t418: R<1> = R([vbicq_u32(t404[0], t415[0])]);
																											if any(&t417) {
																												let t419 = ix_on(t417, t0);
																												let t420 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t419, 208);
																												let t421 = ix_on(t417, t0);
																												let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t421, 208);
																												let t423 = t422 + splat64(27u64.wrapping_mul(4u64));
																												let t424 = lda_u32(t423, t417);
																												let t425: R<1> = R([t424[0]]);
																												let t426 = t420 - cat_w(t425, Z1);
																												t416 = R(core::array::from_fn(|r| vbslq_u32(t417[0], t426[r], t416[r])));
																											}
																											if any(&t418) {
																												let t427 = ix_on(t418, t0);
																												let t428 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t427, 208);
																												let t429 = t428 + splat64(26u64.wrapping_mul(4u64));
																												let t430 = lda_u32(t429, t418);
																												let t431: R<1> = R([vceqq_u32(t430[0], t40[0])]);
																												let mut t432 = Z2;
																												let t433: R<1> = R([vandq_u32(t418[0], t431[0])]);
																												let t434: R<1> = R([vbicq_u32(t418[0], t431[0])]);
																												{
																													let t435 = splat64(0u64);
																													t432 = R(core::array::from_fn(|r| vbslq_u32(t433[0], t435[r], t432[r])));
																												}
																												if any(&t434) {
																													let t436 = ix_on(t434, t0);
																													let t437 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t436, 208);
																													let t438 = t437 + splat64(28u64.wrapping_mul(4u64));
																													let t439 = lda_u32(t438, t434);
																													let t440 = x2 + splat64(16u64);
																													let t441: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																													let t442 = ldj_u64(|j| (t441[j] as *const u8) as *const u8);
																													let t443 = shr64(t442, 32u64 as u32);
																													let t444: R<1> = R([t443[0]]);
																													let t445: R<1> = R([vceqq_u32(t439[0], t444[0])]);
																													let mut t446 = Z2;
																													let t447: R<1> = R([vandq_u32(t434[0], t445[0])]);
																													let t448: R<1> = R([vbicq_u32(t434[0], t445[0])]);
																													if any(&t447) {
																														let t449 = ix_on(t447, t0);
																														let t450 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t449, 208);
																														let t451 = ix_on(t447, t0);
																														let t452 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t451, 208);
																														let t453 = t452 + splat64(29u64.wrapping_mul(4u64));
																														let t454 = lda_u32(t453, t447);
																														let t455: R<1> = R([t454[0]]);
																														let t456 = t450 - cat_w(t455, Z1);
																														t446 = R(core::array::from_fn(|r| vbslq_u32(t447[0], t456[r], t446[r])));
																													}
																													if any(&t448) {
																														let t457 = ix_on(t448, t0);
																														let t458 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t457, 208);
																														let t459 = t458 + splat64(28u64.wrapping_mul(4u64));
																														let t460 = lda_u32(t459, t448);
																														let t461: R<1> = R([vceqq_u32(t460[0], t40[0])]);
																														let mut t462 = Z2;
																														let t463: R<1> = R([vandq_u32(t448[0], t461[0])]);
																														let t464: R<1> = R([vbicq_u32(t448[0], t461[0])]);
																														{
																															let t465 = splat64(0u64);
																															t462 = R(core::array::from_fn(|r| vbslq_u32(t463[0], t465[r], t462[r])));
																														}
																														if any(&t464) {
																															let t466 = ix_on(t464, t0);
																															let t467 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t466, 208);
																															let t468 = t467 + splat64(30u64.wrapping_mul(4u64));
																															let t469 = lda_u32(t468, t464);
																															let t470 = x2 + splat64(16u64);
																															let t471: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																															let t472 = ldj_u64(|j| (t471[j] as *const u8) as *const u8);
																															let t473 = shr64(t472, 32u64 as u32);
																															let t474: R<1> = R([t473[0]]);
																															let t475: R<1> = R([vceqq_u32(t469[0], t474[0])]);
																															let mut t476 = Z2;
																															let t477: R<1> = R([vandq_u32(t464[0], t475[0])]);
																															let t478: R<1> = R([vbicq_u32(t464[0], t475[0])]);
																															if any(&t477) {
																																let t479 = ix_on(t477, t0);
																																let t480 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t479, 208);
																																let t481 = ix_on(t477, t0);
																																let t482 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t481, 208);
																																let t483 = t482 + splat64(31u64.wrapping_mul(4u64));
																																let t484 = lda_u32(t483, t477);
																																let t485: R<1> = R([t484[0]]);
																																let t486 = t480 - cat_w(t485, Z1);
																																t476 = R(core::array::from_fn(|r| vbslq_u32(t477[0], t486[r], t476[r])));
																															}
																															if any(&t478) {
																																let t487 = ix_on(t478, t0);
																																let t488 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t487, 208);
																																let t489 = t488 + splat64(30u64.wrapping_mul(4u64));
																																let t490 = lda_u32(t489, t478);
																																let t491: R<1> = R([vceqq_u32(t490[0], t40[0])]);
																																let mut t492 = Z2;
																																let t493: R<1> = R([vandq_u32(t478[0], t491[0])]);
																																let t494: R<1> = R([vbicq_u32(t478[0], t491[0])]);
																																{
																																	let t495 = splat64(0u64);
																																	t492 = R(core::array::from_fn(|r| vbslq_u32(t493[0], t495[r], t492[r])));
																																}
																																if any(&t494) {
																																	let t496 = ix_on(t494, t0);
																																	let t497 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t496, 208);
																																	let t498 = t497 + splat64(32u64.wrapping_mul(4u64));
																																	let t499 = lda_u32(t498, t494);
																																	let t500 = x2 + splat64(16u64);
																																	let t501: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																	let t502 = ldj_u64(|j| (t501[j] as *const u8) as *const u8);
																																	let t503 = shr64(t502, 32u64 as u32);
																																	let t504: R<1> = R([t503[0]]);
																																	let t505: R<1> = R([vceqq_u32(t499[0], t504[0])]);
																																	let mut t506 = Z2;
																																	let t507: R<1> = R([vandq_u32(t494[0], t505[0])]);
																																	let t508: R<1> = R([vbicq_u32(t494[0], t505[0])]);
																																	if any(&t507) {
																																		let t509 = ix_on(t507, t0);
																																		let t510 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t509, 208);
																																		let t511 = ix_on(t507, t0);
																																		let t512 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t511, 208);
																																		let t513 = t512 + splat64(33u64.wrapping_mul(4u64));
																																		let t514 = lda_u32(t513, t507);
																																		let t515: R<1> = R([t514[0]]);
																																		let t516 = t510 - cat_w(t515, Z1);
																																		t506 = R(core::array::from_fn(|r| vbslq_u32(t507[0], t516[r], t506[r])));
																																	}
																																	if any(&t508) {
																																		let t517 = ix_on(t508, t0);
																																		let t518 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t517, 208);
																																		let t519 = t518 + splat64(32u64.wrapping_mul(4u64));
																																		let t520 = lda_u32(t519, t508);
																																		let t521: R<1> = R([vceqq_u32(t520[0], t40[0])]);
																																		let mut t522 = Z2;
																																		let t523: R<1> = R([vandq_u32(t508[0], t521[0])]);
																																		let t524: R<1> = R([vbicq_u32(t508[0], t521[0])]);
																																		{
																																			let t525 = splat64(0u64);
																																			t522 = R(core::array::from_fn(|r| vbslq_u32(t523[0], t525[r], t522[r])));
																																		}
																																		if any(&t524) {
																																			let t526 = ix_on(t524, t0);
																																			let t527 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t526, 208);
																																			let t528 = t527 + splat64(34u64.wrapping_mul(4u64));
																																			let t529 = lda_u32(t528, t524);
																																			let t530 = x2 + splat64(16u64);
																																			let t531: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																			let t532 = ldj_u64(|j| (t531[j] as *const u8) as *const u8);
																																			let t533 = shr64(t532, 32u64 as u32);
																																			let t534: R<1> = R([t533[0]]);
																																			let t535: R<1> = R([vceqq_u32(t529[0], t534[0])]);
																																			let mut t536 = Z2;
																																			let t537: R<1> = R([vandq_u32(t524[0], t535[0])]);
																																			let t538: R<1> = R([vbicq_u32(t524[0], t535[0])]);
																																			if any(&t537) {
																																				let t539 = ix_on(t537, t0);
																																				let t540 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t539, 208);
																																				let t541 = ix_on(t537, t0);
																																				let t542 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t541, 208);
																																				let t543 = t542 + splat64(35u64.wrapping_mul(4u64));
																																				let t544 = lda_u32(t543, t537);
																																				let t545: R<1> = R([t544[0]]);
																																				let t546 = t540 - cat_w(t545, Z1);
																																				t536 = R(core::array::from_fn(|r| vbslq_u32(t537[0], t546[r], t536[r])));
																																			}
																																			if any(&t538) {
																																				let t547 = ix_on(t538, t0);
																																				let t548 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t547, 208);
																																				let t549 = t548 + splat64(34u64.wrapping_mul(4u64));
																																				let t550 = lda_u32(t549, t538);
																																				let t551: R<1> = R([vceqq_u32(t550[0], t40[0])]);
																																				let mut t552 = Z2;
																																				let t553: R<1> = R([vandq_u32(t538[0], t551[0])]);
																																				let t554: R<1> = R([vbicq_u32(t538[0], t551[0])]);
																																				{
																																					let t555 = splat64(0u64);
																																					t552 = R(core::array::from_fn(|r| vbslq_u32(t553[0], t555[r], t552[r])));
																																				}
																																				if any(&t554) {
																																					let t556 = ix_on(t554, t0);
																																					let t557 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t556, 208);
																																					let t558 = t557 + splat64(36u64.wrapping_mul(4u64));
																																					let t559 = lda_u32(t558, t554);
																																					let t560 = x2 + splat64(16u64);
																																					let t561: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																					let t562 = ldj_u64(|j| (t561[j] as *const u8) as *const u8);
																																					let t563 = shr64(t562, 32u64 as u32);
																																					let t564: R<1> = R([t563[0]]);
																																					let t565: R<1> = R([vceqq_u32(t559[0], t564[0])]);
																																					let mut t566 = Z2;
																																					let t567: R<1> = R([vandq_u32(t554[0], t565[0])]);
																																					let t568: R<1> = R([vbicq_u32(t554[0], t565[0])]);
																																					if any(&t567) {
																																						let t569 = ix_on(t567, t0);
																																						let t570 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t569, 208);
																																						let t571 = ix_on(t567, t0);
																																						let t572 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t571, 208);
																																						let t573 = t572 + splat64(37u64.wrapping_mul(4u64));
																																						let t574 = lda_u32(t573, t567);
																																						let t575: R<1> = R([t574[0]]);
																																						let t576 = t570 - cat_w(t575, Z1);
																																						t566 = R(core::array::from_fn(|r| vbslq_u32(t567[0], t576[r], t566[r])));
																																					}
																																					if any(&t568) {
																																						let t577 = ix_on(t568, t0);
																																						let t578 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t577, 208);
																																						let t579 = t578 + splat64(36u64.wrapping_mul(4u64));
																																						let t580 = lda_u32(t579, t568);
																																						let t581: R<1> = R([vceqq_u32(t580[0], t40[0])]);
																																						let mut t582 = Z2;
																																						let t583: R<1> = R([vandq_u32(t568[0], t581[0])]);
																																						let t584: R<1> = R([vbicq_u32(t568[0], t581[0])]);
																																						{
																																							let t585 = splat64(0u64);
																																							t582 = R(core::array::from_fn(|r| vbslq_u32(t583[0], t585[r], t582[r])));
																																						}
																																						if any(&t584) {
																																							let t586 = ix_on(t584, t0);
																																							let t587 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t586, 208);
																																							let t588 = t587 + splat64(38u64.wrapping_mul(4u64));
																																							let t589 = lda_u32(t588, t584);
																																							let t590 = x2 + splat64(16u64);
																																							let t591: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																							let t592 = ldj_u64(|j| (t591[j] as *const u8) as *const u8);
																																							let t593 = shr64(t592, 32u64 as u32);
																																							let t594: R<1> = R([t593[0]]);
																																							let t595: R<1> = R([vceqq_u32(t589[0], t594[0])]);
																																							let mut t596 = Z2;
																																							let t597: R<1> = R([vandq_u32(t584[0], t595[0])]);
																																							let t598: R<1> = R([vbicq_u32(t584[0], t595[0])]);
																																							if any(&t597) {
																																								let t599 = ix_on(t597, t0);
																																								let t600 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t599, 208);
																																								let t601 = ix_on(t597, t0);
																																								let t602 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t601, 208);
																																								let t603 = t602 + splat64(39u64.wrapping_mul(4u64));
																																								let t604 = lda_u32(t603, t597);
																																								let t605: R<1> = R([t604[0]]);
																																								let t606 = t600 - cat_w(t605, Z1);
																																								t596 = R(core::array::from_fn(|r| vbslq_u32(t597[0], t606[r], t596[r])));
																																							}
																																							if any(&t598) {
																																								let t607 = ix_on(t598, t0);
																																								let t608 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t607, 208);
																																								let t609 = t608 + splat64(38u64.wrapping_mul(4u64));
																																								let t610 = lda_u32(t609, t598);
																																								let t611: R<1> = R([vceqq_u32(t610[0], t40[0])]);
																																								let mut t612 = Z2;
																																								let t613: R<1> = R([vandq_u32(t598[0], t611[0])]);
																																								let t614: R<1> = R([vbicq_u32(t598[0], t611[0])]);
																																								{
																																									let t615 = splat64(0u64);
																																									t612 = R(core::array::from_fn(|r| vbslq_u32(t613[0], t615[r], t612[r])));
																																								}
																																								{
																																									let t616 = splat64(0u64);
																																									t612 = R(core::array::from_fn(|r| vbslq_u32(t614[0], t616[r], t612[r])));
																																								}
																																								t596 = R(core::array::from_fn(|r| vbslq_u32(t598[0], t612[r], t596[r])));
																																							}
																																							t582 = R(core::array::from_fn(|r| vbslq_u32(t584[0], t596[r], t582[r])));
																																						}
																																						t566 = R(core::array::from_fn(|r| vbslq_u32(t568[0], t582[r], t566[r])));
																																					}
																																					t552 = R(core::array::from_fn(|r| vbslq_u32(t554[0], t566[r], t552[r])));
																																				}
																																				t536 = R(core::array::from_fn(|r| vbslq_u32(t538[0], t552[r], t536[r])));
																																			}
																																			t522 = R(core::array::from_fn(|r| vbslq_u32(t524[0], t536[r], t522[r])));
																																		}
																																		t506 = R(core::array::from_fn(|r| vbslq_u32(t508[0], t522[r], t506[r])));
																																	}
																																	t492 = R(core::array::from_fn(|r| vbslq_u32(t494[0], t506[r], t492[r])));
																																}
																																t476 = R(core::array::from_fn(|r| vbslq_u32(t478[0], t492[r], t476[r])));
																															}
																															t462 = R(core::array::from_fn(|r| vbslq_u32(t464[0], t476[r], t462[r])));
																														}
																														t446 = R(core::array::from_fn(|r| vbslq_u32(t448[0], t462[r], t446[r])));
																													}
																													t432 = R(core::array::from_fn(|r| vbslq_u32(t434[0], t446[r], t432[r])));
																												}
																												t416 = R(core::array::from_fn(|r| vbslq_u32(t418[0], t432[r], t416[r])));
																											}
																											t402 = R(core::array::from_fn(|r| vbslq_u32(t404[0], t416[r], t402[r])));
																										}
																										t386 = R(core::array::from_fn(|r| vbslq_u32(t388[0], t402[r], t386[r])));
																									}
																									t372 = R(core::array::from_fn(|r| vbslq_u32(t374[0], t386[r], t372[r])));
																								}
																								t356 = R(core::array::from_fn(|r| vbslq_u32(t358[0], t372[r], t356[r])));
																							}
																							t342 = R(core::array::from_fn(|r| vbslq_u32(t344[0], t356[r], t342[r])));
																						}
																						t326 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t342[r], t326[r])));
																					}
																					t312 = R(core::array::from_fn(|r| vbslq_u32(t314[0], t326[r], t312[r])));
																				}
																				t296 = R(core::array::from_fn(|r| vbslq_u32(t298[0], t312[r], t296[r])));
																			}
																			t282 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t296[r], t282[r])));
																		}
																		t266 = R(core::array::from_fn(|r| vbslq_u32(t268[0], t282[r], t266[r])));
																	}
																	t252 = R(core::array::from_fn(|r| vbslq_u32(t254[0], t266[r], t252[r])));
																}
																t236 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t252[r], t236[r])));
															}
															t222 = R(core::array::from_fn(|r| vbslq_u32(t224[0], t236[r], t222[r])));
														}
														t206 = R(core::array::from_fn(|r| vbslq_u32(t208[0], t222[r], t206[r])));
													}
													t192 = R(core::array::from_fn(|r| vbslq_u32(t194[0], t206[r], t192[r])));
												}
												t176 = R(core::array::from_fn(|r| vbslq_u32(t178[0], t192[r], t176[r])));
											}
											t162 = R(core::array::from_fn(|r| vbslq_u32(t164[0], t176[r], t162[r])));
										}
										t146 = R(core::array::from_fn(|r| vbslq_u32(t148[0], t162[r], t146[r])));
									}
									t132 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t146[r], t132[r])));
								}
								t116 = R(core::array::from_fn(|r| vbslq_u32(t118[0], t132[r], t116[r])));
							}
							t102 = R(core::array::from_fn(|r| vbslq_u32(t104[0], t116[r], t102[r])));
						}
						t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t102[r], t86[r])));
					}
					t72 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t86[r], t72[r])));
				}
				t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t72[r], t56[r])));
			}
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t56[r], t42[r])));
		}
		t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t42[r], t25[r])));
	}
	let t617 = x2 + splat64(16u64);
	let t618: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
	let t619 = ldj_u64(|j| (t618[j] as *const u8) as *const u8);
	let t620: R<1> = R([t619[0]]);
	let t621: R<1> = R([t620[0]]);
	let t622 = t25 + cat_w(t621, Z1);
	res = t622 + splat64(320u64);
	return res;
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a65648a5ac5d0ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `rel_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b338fba2b1669bf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: u32, x5: bool) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(x6[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		t5 = R([vbslq_u32(t6[0], x6[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10: R<1> = R([vmulq_u32(t9[0], x7[0])]);
	let t11 = splat(8u32);
	x9 = i59c3730dd6eb9d73(l, lid0, live, arg5, x2, t10, t11);
	x10 = i13aaad50c5777d28(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x9[0], t12[0])]);
	let t14: R<1> = R([vceqq_u32(x10[0], t12[0])]);
	let t15: R<1> = R([vorrq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t16[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20: R<1> = R([vcltq_u32(t19[0], x6[0])]);
			t18 = R([vandq_u32(t18[0], t20[0])]);
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22: R<1> = R([vaddq_u32(x9[0], t21[0])]);
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words1(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26: R<1> = R([vaddq_u32(x9[0], t25[0])]);
			let t27: R<1> = R([vaddq_u32(t26[0], t11[0])]);
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words1(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33: R<1> = R([vaddq_u32(x10[0], t32[0])]);
			let t34 = splat64(0u64);
			let t35 = words1(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			ie9bd61efa50485c8(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44: R<1> = R([vaddq_u32(x3[0], t43[0])]);
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			ie9bd61efa50485c8(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50: R<1> = R([vmulq_u32(t11[0], x7[0])]);
			x13 = i59c3730dd6eb9d73(l, lid0, live, arg5, x2, t50, t11);
			let t51: R<1> = R([vceqq_u32(x13[0], t12[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56: R<1> = R([vcltq_u32(t55[0], x7[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58: R<1> = R([vaddq_u32(x13[0], t57[0])]);
					let t59 = splat64(0u64);
					let t60 = words1(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64: R<1> = R([vaddq_u32(x3[0], t63[0])]);
				let t65: R<1> = R([vmulq_u32(t11[0], x6[0])]);
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let t69 = core::mem::transmute::<R<1>, [u32; 16]>(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					ie9bd61efa50485c8(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `order_seal_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b970d3a35d1c659(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i862f2b8e72c398b1(l, lid0, live, x0, x1, x2);
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `merge_seal_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba8b8fbc5d7a30c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i9d2450a004f66f1e(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i9d2450a004f66f1e(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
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

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd7088dd0d5d4bf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8) -> [[u8; 168]; 16] {
	let mut x6 = [[0u8; 168]; 16];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 16] = [[0u8; 168]; 16];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words1(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x5 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t8 = x4 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t9 = lda_u32(t8, live);
		let t10 = words1(t1);
		stj_u32(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t10[j] as usize * 168));
		let t11 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `own_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c2a3d9c23a13c17(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
			let mut t10 = [0u32; 32];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, t7[j], t8[j], t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[16 + j] = vgetq_lane_u32::<0>(t12[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			t5 = if35fd75954237fb2(l, lid0, t0, x0, x1, x2, t4);
		}
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
			let mut t17 = [0u32; 32];
			let mut t18 = t14;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = idca0ce2b1f0451bc(l, lid0, splat(u32::MAX), x0, 0u32, (t15[16 + j] as u64) << 32 | t15[j] as u64, (t16[16 + j] as u64) << 32 | t16[j] as u64);
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			let t21 = splat64(x0 as usize as u64);
			t13 = i39655ea548907860(l, lid0, t0, t21, 0u32, x5, t5);
		}
		x5 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t13[r], x5[r])));
		let t22: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t23 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c76c7b0229cf34c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x2 = ld_u32(x1b as *const u8, t1, 40);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vcltq_u32(x2[0], t4[0])]);
	let t6 = ix_on(live, t2);
	let t7 = ld_u64(x0b as *const u8, t6, 40);
	let t8: R<1> = R([x2[0]]);
	let t9 = t7 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = splat(123i32 as u32);
	let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	if any(&t14) {
		let t15 = splat(1u32);
		let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
		x3 = R([vbslq_u32(t14[0], t16[0], x3[0])]);
		x4 = R([vbslq_u32(t14[0], x3[0], x4[0])]);
		let mut t17 = t14;
		loop {
			let t18 = bits(&t17);
			if t18.count_ones() <= 2 {
				let mut t19 = t18;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t20[j];
					loop {
						let mut t21: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t21 {
							t21 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t21 { break; }
						let t22 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t23 = words1(x4);
					t23[j] = x4_j as u32;
					x4 = regs1(t23);
				}
				break;
			}
			let t24 = ix_on(t17, t2);
			let t25 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t24, 40);
			let t26: R<1> = R([vcltq_u32(x4[0], t25[0])]);
			let t27 = ix_on(t17, t2);
			let t28 = ld_u64(x0b as *const u8, t27, 40);
			let t29: R<1> = R([x4[0]]);
			let t30 = t28 + cat_w(t29, Z1);
			let t31 = lda_u8(t30, t17);
			let t32 = splat(125i32 as u32);
			let t33: R<1> = R([vcneq_u32(t31[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t26[0], t33[0])]);
			t17 = R([vandq_u32(t17[0], t34[0])]);
			if !any(&t17) { break; }
			let t35: R<1> = R([vandq_u32(t17[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t14, t2);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 40);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t14[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t14[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t15[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t14[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t13[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t2);
		let t46 = ld_u64(x0b as *const u8, t45, 40);
		let t47 = ix_on(t44, t2);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
			let mut t54 = [0u32; 16];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
		} else {
			t49 = i10dfb54ebaf6a1b2(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = R([vbslq_u32(t44[0], t49[0], x5[0])]);
		x4 = R([vbslq_u32(t44[0], t49[0], x4[0])]);
		let t57 = splat(4294967295u32);
		let t58: R<1> = R([vceqq_u32(x4[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t44[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t57[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t2);
		let t61 = ld_u64(x0b as *const u8, t60, 40);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = i44b6451f94dd9343(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		let t70 = words1(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t70[j] as usize * 40));
		let t71 = splat(4294967295u32);
		let t72: R<1> = R([vceqq_u32(x6[0], t71[0])]);
		let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
		{
			res = R([vbslq_u32(t73[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], t73[0])]);
		}
		if any(&live) {
			let t74 = splat(55296u32);
			let t75: R<1> = R([vcgeq_u32(x6[0], t74[0])]);
			let t76 = splat(56320u32);
			let t77: R<1> = R([vcltq_u32(x6[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(t75[0], t77[0])]);
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t81 = ix_on(live, t2);
			let t82 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t81, 40);
			let t83: R<1> = R([vcltq_u32(t80[0], t82[0])]);
			let t84: R<1> = R([vandq_u32(t78[0], t83[0])]);
			let t85 = ix_on(live, t2);
			let t86 = ld_u64(x0b as *const u8, t85, 40);
			let t87: R<1> = R([x5[0]]);
			let t88 = t86 + cat_w(t87, Z1);
			let t89 = lda_u8(t88, live);
			let t90 = splat(92i32 as u32);
			let t91: R<1> = R([vceqq_u32(t89[0], t90[0])]);
			let t92: R<1> = R([vandq_u32(t84[0], t91[0])]);
			let t93 = ix_on(live, t2);
			let t94 = ld_u64(x0b as *const u8, t93, 40);
			let t95: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t96: R<1> = R([t95[0]]);
			let t97 = t94 + cat_w(t96, Z1);
			let t98 = lda_u8(t97, live);
			let t99 = splat(117i32 as u32);
			let t100: R<1> = R([vceqq_u32(t98[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t92[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(live[0], t101[0])]);
			if any(&t102) {
				let t103 = ix_on(t102, t2);
				let t104 = ld_u64(x0b as *const u8, t103, 40);
				let t105 = splat(2u32);
				let t106: R<1> = R([vaddq_u32(x5[0], t105[0])]);
				let t107 = ix_on(t102, t2);
				let t108 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t107, 40);
				let t109: R<1>;
				let t110 = bits(&t102);
				if t110.count_ones() <= 2 {
					let t111 = core::mem::transmute::<R<2>, [u32; 32]>(t104);
					let t112 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(t108);
					let mut t114 = [0u32; 16];
					let mut t115 = t110;
					while t115 != 0 {
						let j = t115.trailing_zeros() as usize;
						t115 &= t115 - 1;
						let t116 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], t113[j], 4u32);
						t114[j] = t116;
					}
					t109 = core::mem::transmute::<[u32; 16], R<1>>(t114);
				} else {
					t109 = i10dfb54ebaf6a1b2(l, lid0, t102, t104, t106, t108, 4u32);
				}
				x7 = t109;
				let t117: R<1> = R([vceqq_u32(x7[0], t71[0])]);
				let mut t118 = Z1;
				let t119: R<1> = R([vandq_u32(t102[0], t117[0])]);
				let t120: R<1> = R([vbicq_u32(t102[0], t117[0])]);
				{
					t118 = R([vbslq_u32(t119[0], t71[0], t118[0])]);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t2);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123: R<1> = R([vaddq_u32(x5[0], t105[0])]);
					let t124: R<1>;
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(t123);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t129 = [0u32; 16];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = core::mem::transmute::<[u32; 16], R<1>>(t129);
					} else {
						t124 = i44b6451f94dd9343(l, lid0, t120, t122, t123, x7);
					}
					t118 = R([vbslq_u32(t120[0], t124[0], t118[0])]);
				}
				x8 = t118;
				let t132: R<1> = R([vcgeq_u32(x8[0], t76[0])]);
				let t133 = splat(57344u32);
				let t134: R<1> = R([vcltq_u32(x8[0], t133[0])]);
				let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
				let t136: R<1> = R([vandq_u32(t102[0], t135[0])]);
				if any(&t136) {
					let t137 = words1(t0);
					stj_u32(t136, x7, |j| (x1b as *mut u8).add(t137[j] as usize * 40));
					let t138: R<1> = R([vsubq_u32(x6[0], t74[0])]);
					let t139: R<1> = R([vshlq_u32(t138[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t140 = splat(65536u32);
					let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
					let t142: R<1> = R([vsubq_u32(x8[0], t76[0])]);
					let t143: R<1> = R([vaddq_u32(t141[0], t142[0])]);
					res = R([vbslq_u32(t136[0], t143[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
			}
			if any(&live) {
				let t144: R<1>;
				let t145 = bits(&live);
				if t145.count_ones() <= 2 {
					let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t147 = [0u32; 16];
					let mut t148 = t145;
					while t148 != 0 {
						let j = t148.trailing_zeros() as usize;
						t148 &= t148 - 1;
						let t149 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t146[j]);
						t147[j] = if t149 { u32::MAX } else { 0 };
					}
					t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
				} else {
					t144 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t150 = Z1;
				let t151: R<1> = R([vandq_u32(live[0], t144[0])]);
				let t152: R<1> = R([vbicq_u32(live[0], t144[0])]);
				{
					t150 = R([vbslq_u32(t151[0], x6[0], t150[0])]);
				}
				{
					t150 = R([vbslq_u32(t152[0], t71[0], t150[0])]);
				}
				res = R([vbslq_u32(live[0], t150[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cfb910094664e5b(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = id982f4f7252625ec(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ia94c9133c5bbfa1d(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x3 = i6eb43b5122854651(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_rank_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d180aa8a3427080(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t0 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	let t1 = ie4bbd2ef4cb219d2(l, lid0, live, x3);
	let t2 = if322c36acae7367f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z1;
	let t6 = words1(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8: R<1> = R([vaddq_u32(t5[0], t7[0])]);
	let t9 = words1(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `named_blocks_named_blocks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d5c2e418078265d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i358ef168108312f9(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i358ef168108312f9(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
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

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d881ea48724f194(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t2[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5: R<1> = R([vcltq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t8 = splat(192u32);
			let t9: R<1> = R([vorrq_u32(t8[0], t7[0])]);
			let t10 = splat(63u32);
			let t11: R<1> = R([vandq_u32(x0[0], t10[0])]);
			let t12: R<1> = R([vorrq_u32(t0[0], t11[0])]);
			let t13: R<1> = R([vshlq_u32(t12[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t14: R<1> = R([vorrq_u32(t9[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t14[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t15 = splat(2u32);
			res = R([vbslq_u32(t6[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17: R<1> = R([vcltq_u32(x0[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			if any(&t18) {
				let t19: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t20 = splat(224u32);
				let t21: R<1> = R([vorrq_u32(t20[0], t19[0])]);
				let t22: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t23 = splat(63u32);
				let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
				let t25: R<1> = R([vorrq_u32(t0[0], t24[0])]);
				let t26: R<1> = R([vshlq_u32(t25[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(x0[0], t23[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t27[0], t30[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t31[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t32 = splat(3u32);
				res = R([vbslq_u32(t18[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			if any(&live) {
				let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t34 = splat(240u32);
				let t35: R<1> = R([vorrq_u32(t34[0], t33[0])]);
				let t36: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t37 = splat(63u32);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				let t39: R<1> = R([vorrq_u32(t0[0], t38[0])]);
				let t40: R<1> = R([vshlq_u32(t39[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t41: R<1> = R([vorrq_u32(t35[0], t40[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t43: R<1> = R([vandq_u32(t42[0], t37[0])]);
				let t44: R<1> = R([vorrq_u32(t0[0], t43[0])]);
				let t45: R<1> = R([vshlq_u32(t44[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t46: R<1> = R([vorrq_u32(t41[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(x0[0], t37[0])]);
				let t48: R<1> = R([vorrq_u32(t0[0], t47[0])]);
				let t49: R<1> = R([vshlq_u32(t48[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t50: R<1> = R([vorrq_u32(t46[0], t49[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t50[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t51 = splat(4u32);
				res = R([vbslq_u32(live[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_rows_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbd28fc899b0f43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = icfa297f5b042d1cb(l, lid0, live, x0, x4, x6);
	x9 = i5c06cd8fdc5c23b4(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `merge_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dc1d2130937781f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i092b139b10c0a1cb(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de927e637aaac8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
	let mut t3 = [0u32; 16];
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e0f474b12275fc6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32, x4: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x5 = i2768344955b9b038(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = 1u32.wrapping_add(x3);
	x6 = i98c278583e7849c7(l, lid0, live, x0, &mut (*x1), x2, t1, t0);
	x7 = i021962cfc8765814(l, lid0, live, x5);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x4[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t3[0], x5[0])]);
	let t5 = i9dbd0a0ee8a233a2(l, lid0, live, x0, &mut (*x1), x2, x6, t4, 8u32);
	x8 = t5 & x7;
	let t6 = eq64(x8, x7);
	let mut t7 = Z2;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t8) {
		let t10 = x3.wrapping_add(1u32);
		let t11 = i9e924a0b1aa24733(l, lid0, t8, x0, &mut (*x1), x2, t10, x4);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t11[r], t7[r])));
	}
	{
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], x8[r], t7[r])));
	}
	res = t7;
	return res;
}

/// `own_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e4b655707ba4814(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 32];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t4[j] = vgetq_lane_u32::<0>(t6[0]);
				t4[16 + j] = vgetq_lane_u32::<0>(t6[1]);
			}
			t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
		} else {
			t2 = i7e5ffe48d8d65498(l, lid0, t0, x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 32];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[16 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t7 = i7e5ffe48d8d65498(l, lid0, t0, x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t12 = ne64(t2, t7);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5ffe48d8d65498(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i5dc4dbab765c1694(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `rr_sym_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ed83c152c484a34(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i05c981a15f51404a(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `ukl_stc_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fb008987893e92e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: R<2>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([live[0], live[0]]);
	let t1 = x1 & t0;
	let t2 = splat64(x0 as usize as u64) + t1;
	let t3 = splat64(x0 as usize as u64) + x1;
	let t4 = splat(7u32);
	let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x4 = t2 - cat_w(t6, Z1);
	let t7 = addrs_w(x4, live);
	let t8 = splat64(x0 as usize as u64) + x1;
	let t9: R<1> = R([vandq_u32(t8[0], t4[0])]);
	let t10 = splat(8u32);
	x5 = R([vmulq_u32(t9[0], t10[0])]);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t11 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
	let t12: R<1> = R([x5[0]]);
	let t13 = shlv64(splat64(x6), t12);
	let t14 = !t13;
	let t15 = t11 & t14;
	let t16: R<1> = R([x5[0]]);
	let t17 = shlv64(x2, t16);
	let t18 = t15 | t17;
	sta_u64(x4, live, t18);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(x5[0], t19[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(x5[0], t21[0])]);
	let t23 = splat(64u32);
	let t24: R<1> = R([vcgtq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		x7 = R([vsubq_u32(t23[0], x5[0])]);
		let t27 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t28: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t29 = ldj_u64(|j| (t28[j] as *const u8) as *const u8);
		let t30: R<1> = R([x7[0]]);
		let t31 = shrv64(splat64(x6), t30);
		let t32 = !t31;
		let t33 = t29 & t32;
		let t34: R<1> = R([x7[0]]);
		let t35 = shrv64(x2, t34);
		let t36 = t33 | t35;
		let t37 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t38: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t37, t26, t36);
	}
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802454d4e888592b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d297bd6c8e7a1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: &mut [R<1>; 4]) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<1> = R([(*x2)[t0][0]]);
		let t2 = shl64(cat_w(t1, Z1), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7: R<1> = R([veorq_u32(x0[0], t5[0])]);
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = R([t11[0]]);
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ebbc824f838156(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `delta_batch_in_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ffd0943d75c13d(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			x4 = (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				(arg2.wrapping_add((1u32.wrapping_add((x0.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			}
			x5 = 0u32;
			loop {
				if !(x5 < (x0 as *const u32).read_unaligned()) { break; }
				x6 = arg1.wrapping_add((x5.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < (x0.wrapping_add(4usize) as *const u32).read_unaligned()) { break; }
					x8 = (arg2.wrapping_add(((x0.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(x5.wrapping_mul((x0.wrapping_add(4usize) as *const u32).read_unaligned())).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add((65u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810d938260f55650(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `cache_is_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811c2976aac694ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = iedeb92724043aa38(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `merge_passes_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i813664f34f479734(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i9af0e50f5060c569(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i9af0e50f5060c569(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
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

/// `merge_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i813961ecfe4998a8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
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
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i68b1b0592c76ad56(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i10ec81a4ee76e698(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		id6e25722a122a00d(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814a10425bec4c3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `kctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8193aa3baa35a18f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = a0;
	x1_8 = a1;
	x1_12 = a2;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `sk_labels_begin`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81cd153d6211179d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

