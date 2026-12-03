//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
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

/// `delta_group_scan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a48c303a1d836dc(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, shared: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	loop {
		if !(x7 < x2) { break; }
		x8 = x3.wrapping_add(x7);
		let t1 = iota(x8);
		let t2 = splat(x2);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(16 * r))));
			} else {
				let mut t8 = Z1;
				if ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32(x0 as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x9 = t4;
		let t13 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x9, x3, x4, shared);
		let t14 = iota(0u32);
		x10_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x10_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x8) as u64 + 15) <= u32::MAX as u64 && ((x8) as u64) >= ((x2) as u64)) {
		} else if ((x8) as u64 + 15) < ((x2) as u64) {
			let t15: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
			let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t17 = words1(t16);
			stjf_u32(t15, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		} else {
			let t18 = splat(x2);
			let t19: R<1> = R([vcltq_u32(t1[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
				let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t23 = words1(t22);
				stj_u32(t20, t21, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
			}
		}
		x6 = R([vaddq_u32(x6[0], x10_4[0])]);
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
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

/// `wave_head_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7aa7312de0f4467c(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x60 = [[0u8; 128]; 16];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x47: u32 = 0;
	let mut x53: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x64: u32 = 0;
	let [mut x39, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x49, mut x54, mut x58, mut x59, mut x62, mut x65] = [Z1; 13];
	let [mut x50, mut x51, mut x52, mut x55, mut x61, mut x63] = [Z2; 6];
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x37 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x39 = ld_u32(x37 as *const u8, t15, 1);
		let t16: R<1> = R([vshlq_u32(x39[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x40 = (arg2 as *const u32).read_unaligned();
			x41 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x42 = i201bc27394152fbe(l, lid0, live, x33, x36, x37, t1, x40);
			x43 = i29423a9b7faae022(l, lid0, live, x33, x36, x37, t1, x40, x41);
			let t20 = ic1ed42fd1b467e8a(l, lid0, live, x43);
			let t21: R<1> = R([vmvnq_u32(t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = splat64(x37 as usize as u64);
				let t24 = Z1;
				let t25 = i5eb6b67aede8ef98(l, lid0, live, t23, t1, t24);
				let t26 = ix_on(live, t25);
				let t27 = ld_u32(x37 as *const u8, t26, 1);
				let t28 = splat64(x33 as usize as u64);
				let t29 = splat(x40);
				x44 = ib2368cf0b08a1b61(l, lid0, live, t28, t27, t29);
				let t30 = splat(268435455u32);
				x45 = R([vandq_u32(x39[0], t30[0])]);
				let t31 = splat64(x33 as usize as u64);
				x46 = i6b371e870e33c626(l, lid0, live, t31, x44);
				let t32 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = i556270d6317fc0ac(l, lid0, live, arg1, t32, t33, 5u32, x41, 2u32);
				let t35 = splat(x41.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x43[0])]);
				let t37 = splat64(x36 as usize as u64);
				x48 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = ibafe9cd0a020238e(l, lid0, live, x33, x36, x37, t1, x40);
				let t39 = splat(4294967295u32);
				let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					x49 = i3a4fa18d05db9c34(l, lid0, t41, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x38, x32, x40, x41);
					let t42: R<1> = R([vceqq_u32(x49[0], t39[0])]);
					let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t41[0], live[0])]);
					if any(&t44) {
						let t45 = splat(4u32);
						let t46: R<1> = R([vmulq_u32(t45[0], x49[0])]);
						let t47 = splat(2u32);
						let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
						let t49: R<1> = R([vmulq_u32(t45[0], t48[0])]);
						let t50 = splat(384u32);
						let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x38 as *const u8, t52, 1);
						x50 = cat_w(lo(t53), Z1);
						let t54: R<1> = R([vmulq_u32(t45[0], x49[0])]);
						let t55 = splat(1u32);
						let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
						let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
						let t58: R<1> = R([vaddq_u32(t50[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x38 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x51 = x50 + t61;
						let t62: R<1> = R([vcneq_u32(x45[0], t30[0])]);
						let t63 = splat(268435454u32);
						let t64: R<1> = R([vcneq_u32(x45[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
						let t66: R<1> = R([vandq_u32(t44[0], t65[0])]);
						if any(&t66) {
							let t67 = splat(5u32);
							let t68: R<1> = R([vaddq_u32(t67[0], x43[0])]);
							let t69 = ix_on(t66, t68);
							let t70 = arg1 as *const u32;
							let mut t71 = Z1;
							let t72 = words1(t69);
							t71 = ldj_u32(|j| t70.add(t72[j] as usize) as *const u8);
							let t73: R<2>;
							let t74 = bits(&t66);
							if t74.count_ones() <= 2 {
								let t75 = core::mem::transmute::<R<1>, [u32; 16]>(t71);
								let mut t76 = [0u32; 32];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[16 + j] = (t79 >> 32) as u32;
								}
								t73 = core::mem::transmute::<[u32; 32], R<2>>(t76);
							} else {
								t73 = iede743ebd9b24640(l, lid0, t66, t0.as_ptr(), t71);
							}
							x52 = t73;
							let t80 = addrs_w(x52, t66);
							x53 = 0u32;
							let mut t81 = t66;
							loop {
								let t82 = splat(x53);
								let t83: R<1> = R([vcltq_u32(t82[0], x46[0])]);
								t81 = R([vandq_u32(t81[0], t83[0])]);
								if !any(&t81) { break; }
								let t84 = i5ea6cebc646d4a18(l, lid0, t81, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x53);
								let t85 = bits(&t81);
								if t85.count_ones() <= 2 {
									let t86 = core::mem::transmute::<R<2>, [u32; 32]>(x52);
									let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x45);
									let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], x53, ((t88[16 + j] as u64) << 32 | t88[j] as u64) as i64);
									}
								} else {
									let t90 = splat(x53);
									ieada0311f9031904(l, lid0, t81, x52, x45, t90, t84);
								}
								let t91: R<1> = R([vandq_u32(t81[0], live[0])]);
								let t92 = x53;
								x53 = x53.wrapping_add(1u32);
							}
							let t93: R<1> = R([vandq_u32(t66[0], x48[0])]);
							if any(&t93) {
								let t94 = i90a7752f1c9ce374(l, lid0, t93, t0.as_ptr(), x33, x36, t34.as_ptr(), x37, x32);
								let t95 = bits(&t93);
								if t95.count_ones() <= 2 {
									let t96 = core::mem::transmute::<R<2>, [u32; 32]>(x52);
									let t97 = core::mem::transmute::<R<1>, [u32; 16]>(x45);
									let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x46);
									let t99 = core::mem::transmute::<R<2>, [u32; 32]>(t94);
									let mut t100 = t95;
									while t100 != 0 {
										let j = t100.trailing_zeros() as usize;
										t100 &= t100 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t96[16 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j], t98[j], ((t99[16 + j] as u64) << 32 | t99[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t93, x52, x45, x46, t94);
								}
							}
							let t101 = eq64(x50, splat64(0i64 as u64));
							let mut t102 = Z1;
							let t103: R<1> = R([vandq_u32(t66[0], t101[0])]);
							let t104: R<1> = R([vbicq_u32(t66[0], t101[0])]);
							{
								let t105 = splat(1i32 as u32);
								t102 = R([vbslq_u32(t103[0], t105[0], t102[0])]);
							}
							{
								let t106 = splat((-1i32) as u32);
								t102 = R([vbslq_u32(t104[0], t106[0], t102[0])]);
							}
							i53c3321317412bad(l, lid0, t66, x52, x45, t102);
						}
						let t107: R<1> = R([vmulq_u32(t45[0], x49[0])]);
						let t108: R<1> = R([vaddq_u32(t107[0], t13[0])]);
						let t109: R<1> = R([vmulq_u32(t45[0], t108[0])]);
						let t110: R<1> = R([vaddq_u32(t50[0], t109[0])]);
						let t111 = ix_on(t44, t110);
						x54 = ld_u32(x38 as *const u8, t111, 1);
						let t112 = eq64(x50, x51);
						let t113: R<1> = R([vceqq_u32(x54[0], t30[0])]);
						let t114: R<1> = R([vorrq_u32(t112[0], t113[0])]);
						let t115: R<1> = R([vandq_u32(t44[0], t114[0])]);
						{
							live = R([vbicq_u32(live[0], t115[0])]);
						}
						let t116: R<1> = R([vandq_u32(t44[0], live[0])]);
						if any(&t116) {
							let t117: R<1>;
							let t118 = bits(&t116);
							if t118.count_ones() <= 2 {
								let mut t119 = [0u32; 16];
								let mut t120 = t118;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									let t121 = i78cacfbb2dfc687f(l, lid0, splat(u32::MAX), x33, x36, x37, x32.wrapping_add(j as u32), x40);
									t119[j] = vgetq_lane_u32::<0>(t121[0]);
								}
								t117 = core::mem::transmute::<[u32; 16], R<1>>(t119);
							} else {
								t117 = iaec020b2b32100bd(l, lid0, t116, x33, x36, x37, x32, x40);
							}
							let t122 = splat(5u32);
							let t123: R<1> = R([vaddq_u32(t122[0], t117[0])]);
							let t124 = ix_on(t116, t123);
							let t125 = arg1 as *const u32;
							let mut t126 = Z1;
							let t127 = words1(t124);
							t126 = ldj_u32(|j| t125.add(t127[j] as usize) as *const u8);
							let t128: R<2>;
							let t129 = bits(&t116);
							if t129.count_ones() <= 2 {
								let t130 = core::mem::transmute::<R<1>, [u32; 16]>(t126);
								let mut t131 = [0u32; 32];
								let mut t132 = t129;
								while t132 != 0 {
									let j = t132.trailing_zeros() as usize;
									t132 &= t132 - 1;
									let t133 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t130[j]);
									let t134: u64 = t133 as usize as u64;
									t131[j] = t134 as u32;
									t131[16 + j] = (t134 >> 32) as u32;
								}
								t128 = core::mem::transmute::<[u32; 32], R<2>>(t131);
							} else {
								t128 = iede743ebd9b24640(l, lid0, t116, t0.as_ptr(), t126);
							}
							x55 = t128;
							let t135 = addrs_w(x55, t116);
							let t136 = lt64s(splat64(0i64 as u64), x50);
							let t137: R<1> = R([vandq_u32(t116[0], t136[0])]);
							if any(&t137) {
								x56 = 0u32;
								let mut t138 = t137;
								loop {
									let t139 = splat(x56);
									let t140: R<1> = R([vcltq_u32(t139[0], x46[0])]);
									t138 = R([vandq_u32(t138[0], t140[0])]);
									if !any(&t138) { break; }
									let t141 = i5ea6cebc646d4a18(l, lid0, t138, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x56);
									let t142 = bits(&t138);
									if t142.count_ones() <= 2 {
										let t143 = core::mem::transmute::<R<2>, [u32; 32]>(x55);
										let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
										let t145 = core::mem::transmute::<R<2>, [u32; 32]>(t141);
										let mut t146 = t142;
										while t146 != 0 {
											let j = t146.trailing_zeros() as usize;
											t146 &= t146 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j], x56, ((t145[16 + j] as u64) << 32 | t145[j] as u64) as i64);
										}
									} else {
										let t147 = splat(x56);
										ieada0311f9031904(l, lid0, t138, x55, x54, t147, t141);
									}
									let t148: R<1> = R([vandq_u32(t138[0], live[0])]);
									let t149 = x56;
									x56 = x56.wrapping_add(1u32);
								}
								let t150 = bits(&t137);
								if t150.count_ones() <= 2 {
									let t151 = core::mem::transmute::<R<2>, [u32; 32]>(x55);
									let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
									let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x46);
									let t154 = core::mem::transmute::<R<2>, [u32; 32]>(x50);
									let mut t155 = t150;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t151[16 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8, t152[j], t153[j], ((t154[16 + j] as u64) << 32 | t154[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t137, x55, x54, x46, x50);
								}
								let t156 = splat((-1i32) as u32);
								i53c3321317412bad(l, lid0, t137, x55, x54, t156);
								let t157 = x54;
								x54 = R([vsubq_u32(x54[0], t137[0])]);
							}
							let t158 = lt64s(splat64(0i64 as u64), x51);
							let t159: R<1> = R([vandq_u32(t116[0], t158[0])]);
							if any(&t159) {
								x57 = 0u32;
								let mut t160 = t159;
								loop {
									let t161 = splat(x57);
									let t162: R<1> = R([vcltq_u32(t161[0], x46[0])]);
									t160 = R([vandq_u32(t160[0], t162[0])]);
									if !any(&t160) { break; }
									let t163 = i5ea6cebc646d4a18(l, lid0, t160, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x57);
									let t164 = bits(&t160);
									if t164.count_ones() <= 2 {
										let t165 = core::mem::transmute::<R<2>, [u32; 32]>(x55);
										let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
										let t167 = core::mem::transmute::<R<2>, [u32; 32]>(t163);
										let mut t168 = t164;
										while t168 != 0 {
											let j = t168.trailing_zeros() as usize;
											t168 &= t168 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t165[16 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j], x57, ((t167[16 + j] as u64) << 32 | t167[j] as u64) as i64);
										}
									} else {
										let t169 = splat(x57);
										ieada0311f9031904(l, lid0, t160, x55, x54, t169, t163);
									}
									let t170: R<1> = R([vandq_u32(t160[0], live[0])]);
									let t171 = x57;
									x57 = x57.wrapping_add(1u32);
								}
								let t172 = bits(&t159);
								if t172.count_ones() <= 2 {
									let t173 = core::mem::transmute::<R<2>, [u32; 32]>(x55);
									let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
									let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x46);
									let t176 = core::mem::transmute::<R<2>, [u32; 32]>(x51);
									let mut t177 = t172;
									while t177 != 0 {
										let j = t177.trailing_zeros() as usize;
										t177 &= t177 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t173[16 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], t175[j], ((t176[16 + j] as u64) << 32 | t176[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t159, x55, x54, x46, x51);
								}
								let t178 = splat(1i32 as u32);
								i53c3321317412bad(l, lid0, t159, x55, x54, t178);
							}
							live = R([vbicq_u32(live[0], t116[0])]);
						}
					}
				}
				if any(&live) {
					let t179: R<1> = R([vceqq_u32(x45[0], t30[0])]);
					let t180: R<1> = R([vandq_u32(live[0], t179[0])]);
					{
						live = R([vbicq_u32(live[0], t180[0])]);
					}
					if any(&live) {
						let t181 = splat64(x37 as usize as u64);
						let t182 = splat(2u32);
						let t183 = i5eb6b67aede8ef98(l, lid0, live, t181, t1, t182);
						let t184 = ix_on(live, t183);
						x58 = ld_u32(x37 as *const u8, t184, 1);
						let t185 = splat(if (t34.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x59 = R([vandq_u32(x48[0], t185[0])]);
						let t186: R<1> = R([vandq_u32(live[0], x59[0])]);
						if any(&t186) {
							let t187 = i5ae9173c93250a7b(l, lid0, t186, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x60.as_mut_ptr() as *const u8, 0u32);
						}
						let t188 = splat(0i32 as u32);
						let t189: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x58[0]), vreinterpretq_s32_u32(t188[0]))]);
						let t190: R<1> = R([vandq_u32(live[0], t189[0])]);
						if any(&t190) {
							let t191: R<2>;
							let t192 = bits(&t190);
							if t192.count_ones() <= 2 {
								let mut t193 = [0u32; 32];
								let mut t194 = t192;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t196: u64 = t195 as usize as u64;
									t193[j] = t196 as u32;
									t193[16 + j] = (t196 >> 32) as u32;
								}
								t191 = core::mem::transmute::<[u32; 32], R<2>>(t193);
							} else {
								let t197 = i3263a9b19f7c8ac8(l, lid0, t190, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t191 = splat64(t197 as usize as u64);
							}
							x61 = t191;
							let t198 = addrs_w(x61, t190);
							x62 = i2227e7bd6620025f(l, lid0, t190, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x32, x44, x42);
							let t199 = splat(8u32);
							let t200: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t201: R<1> = R([vaddq_u32(t200[0], t24[0])]);
							let t202 = splat(4u32);
							let t203: R<1> = R([vmulq_u32(t202[0], t201[0])]);
							let t204 = splat(448u32);
							let t205: R<1> = R([vaddq_u32(t204[0], t203[0])]);
							let t206: R<1> = R([t205[0]]);
							let t207 = x61 + cat_w(t206, Z1);
							sta_u32(t207, t190, x42);
							let t208: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t209 = splat(1u32);
							let t210: R<1> = R([vaddq_u32(t208[0], t209[0])]);
							let t211: R<1> = R([vmulq_u32(t202[0], t210[0])]);
							let t212: R<1> = R([vaddq_u32(t204[0], t211[0])]);
							let t213: R<1> = R([t212[0]]);
							let t214 = x61 + cat_w(t213, Z1);
							sta_u32(t214, t190, x62);
							let t215: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t216: R<1> = R([vaddq_u32(t215[0], t182[0])]);
							let t217: R<1> = R([vmulq_u32(t202[0], t216[0])]);
							let t218: R<1> = R([vaddq_u32(t204[0], t217[0])]);
							let t219: R<1> = R([t218[0]]);
							let t220 = x61 + cat_w(t219, Z1);
							sta_u32(t220, t190, t24);
							let t221: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t222: R<1> = R([vaddq_u32(t221[0], t13[0])]);
							let t223: R<1> = R([vmulq_u32(t202[0], t222[0])]);
							let t224: R<1> = R([vaddq_u32(t204[0], t223[0])]);
							let t225: R<1> = R([t224[0]]);
							let t226 = x61 + cat_w(t225, Z1);
							sta_u32(t226, t190, t30);
							let mut t227 = Z1;
							let t228: R<1> = R([vandq_u32(t190[0], x59[0])]);
							let t229: R<1> = R([vbicq_u32(t190[0], x59[0])]);
							if any(&t228) {
								let t230: R<1>;
								let t231 = bits(&t228);
								if t231.count_ones() <= 2 {
									let t232 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
									let mut t233 = [0u32; 16];
									let mut t234 = t231;
									while t234 != 0 {
										let j = t234.trailing_zeros() as usize;
										t234 &= t234 - 1;
										let t235 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, t232[j], 2u32);
										t233[j] = t235;
									}
									t230 = core::mem::transmute::<[u32; 16], R<1>>(t233);
								} else {
									let t236 = splat64(x36 as usize as u64);
									t230 = i5fc9e3d704c246fd(l, lid0, t228, t236, x42, 2u32);
								}
								let t237: R<1>;
								let t238 = bits(&t228);
								if t238.count_ones() <= 2 {
									let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
									let mut t240 = [0u32; 16];
									let mut t241 = t238;
									while t241 != 0 {
										let j = t241.trailing_zeros() as usize;
										t241 &= t241 - 1;
										let t242 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, t239[j], 1u32);
										t240[j] = t242;
									}
									t237 = core::mem::transmute::<[u32; 16], R<1>>(t240);
								} else {
									let t243 = splat64(x36 as usize as u64);
									t237 = i5fc9e3d704c246fd(l, lid0, t228, t243, x42, 1u32);
								}
								let t244: R<1> = R([vsubq_u32(t237[0], t209[0])]);
								let t245 = i1c165f4b51a4f777(l, lid0, t228, t0.as_ptr(), t230, x62, t244);
								let t246: R<1> = R([t245[0]]);
								t227 = R([vbslq_u32(t228[0], t246[0], t227[0])]);
							}
							{
								t227 = R([vbslq_u32(t229[0], t24[0], t227[0])]);
							}
							let t247: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t248: R<1> = R([vaddq_u32(t247[0], t202[0])]);
							let t249: R<1> = R([vmulq_u32(t202[0], t248[0])]);
							let t250: R<1> = R([vaddq_u32(t204[0], t249[0])]);
							let t251: R<1> = R([t250[0]]);
							let t252 = x61 + cat_w(t251, Z1);
							sta_u32(t252, t190, t227);
							let mut t253 = Z1;
							let t254: R<1> = R([vandq_u32(t190[0], x59[0])]);
							let t255: R<1> = R([vbicq_u32(t190[0], x59[0])]);
							{
								t253 = R([vbslq_u32(t254[0], t209[0], t253[0])]);
							}
							{
								t253 = R([vbslq_u32(t255[0], t24[0], t253[0])]);
							}
							let t256: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t257 = splat(5u32);
							let t258: R<1> = R([vaddq_u32(t256[0], t257[0])]);
							let t259: R<1> = R([vmulq_u32(t202[0], t258[0])]);
							let t260: R<1> = R([vaddq_u32(t204[0], t259[0])]);
							let t261: R<1> = R([t260[0]]);
							let t262 = x61 + cat_w(t261, Z1);
							sta_u32(t262, t190, t253);
							let t263: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t264: R<1> = R([vaddq_u32(t263[0], t17[0])]);
							let t265: R<1> = R([vmulq_u32(t202[0], t264[0])]);
							let t266: R<1> = R([vaddq_u32(t204[0], t265[0])]);
							let t267: R<1> = R([t266[0]]);
							let t268 = x61 + cat_w(t267, Z1);
							sta_u32(t268, t190, t24);
							let t269: R<1> = R([vmulq_u32(t199[0], x45[0])]);
							let t270 = splat(7u32);
							let t271: R<1> = R([vaddq_u32(t269[0], t270[0])]);
							let t272: R<1> = R([vmulq_u32(t202[0], t271[0])]);
							let t273: R<1> = R([vaddq_u32(t204[0], t272[0])]);
							let t274: R<1> = R([t273[0]]);
							let t275 = x61 + cat_w(t274, Z1);
							sta_u32(t275, t190, t24);
							let t276: R<1> = R([vandq_u32(t190[0], x59[0])]);
							if any(&t276) {
								let t277: R<2>;
								let t278 = bits(&t276);
								if t278.count_ones() <= 2 {
									let mut t279 = [0u32; 32];
									let mut t280 = t278;
									while t280 != 0 {
										let j = t280.trailing_zeros() as usize;
										t280 &= t280 - 1;
										let t281 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t282: u64 = t281 as usize as u64;
										t279[j] = t282 as u32;
										t279[16 + j] = (t282 >> 32) as u32;
									}
									t277 = core::mem::transmute::<[u32; 32], R<2>>(t279);
								} else {
									let t283 = i3263a9b19f7c8ac8(l, lid0, t276, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t277 = splat64(t283 as usize as u64);
								}
								let t284: R<1> = R([vshlq_u32(x43[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t285 = splat(2147483648u32);
								let t286: R<1> = R([vorrq_u32(t285[0], t284[0])]);
								let t287: R<1> = R([vaddq_u32(x45[0], t209[0])]);
								let t288: R<1> = R([vorrq_u32(t286[0], t287[0])]);
								let t289 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								ic31840a4f3210687(l, lid0, t276, t0.as_ptr(), x36, t34.as_ptr(), t277, x43, x60.as_mut_ptr() as *const u8, 0u32, x46, t289, t288);
							}
							live = R([vbicq_u32(live[0], t190[0])]);
						}
						if any(&live) {
							let t290 = splat(5u32);
							let t291: R<1> = R([vaddq_u32(t290[0], x43[0])]);
							let t292 = ix_on(live, t291);
							let t293 = arg1 as *const u32;
							let mut t294 = Z1;
							let t295 = words1(t292);
							t294 = ldj_u32(|j| t293.add(t295[j] as usize) as *const u8);
							x63 = iede743ebd9b24640(l, lid0, live, t0.as_ptr(), t294);
							let t296 = addrs_w(x63, live);
							x64 = 0u32;
							let mut t297 = live;
							loop {
								let t298 = splat(x64);
								let t299: R<1> = R([vcltq_u32(t298[0], x46[0])]);
								t297 = R([vandq_u32(t297[0], t299[0])]);
								if !any(&t297) { break; }
								let t300 = i5ea6cebc646d4a18(l, lid0, t297, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, t1, x44, x64);
								let t301 = bits(&t297);
								if t301.count_ones() <= 2 {
									let t302 = core::mem::transmute::<R<2>, [u32; 32]>(x63);
									let t303 = core::mem::transmute::<R<1>, [u32; 16]>(x45);
									let t304 = core::mem::transmute::<R<2>, [u32; 32]>(t300);
									let mut t305 = t301;
									while t305 != 0 {
										let j = t305.trailing_zeros() as usize;
										t305 &= t305 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t302[16 + j] as u64) << 32 | t302[j] as u64) as usize as *const u8, t303[j], x64, ((t304[16 + j] as u64) << 32 | t304[j] as u64) as i64);
									}
								} else {
									let t306 = splat(x64);
									ieada0311f9031904(l, lid0, t297, x63, x45, t306, t300);
								}
								let t307: R<1> = R([vandq_u32(t297[0], live[0])]);
								let t308 = x64;
								x64 = x64.wrapping_add(1u32);
							}
							let mut t309 = Z1;
							let t310: R<1> = R([vandq_u32(live[0], x48[0])]);
							let t311: R<1> = R([vbicq_u32(live[0], x48[0])]);
							if any(&t310) {
								let t312: R<1>;
								let t313 = bits(&t310);
								if t313.count_ones() <= 2 {
									let mut t314 = [0u32; 16];
									let mut t315 = t313;
									while t315 != 0 {
										let j = t315.trailing_zeros() as usize;
										t315 &= t315 - 1;
										let t316 = i555a9be04285c0b4(l, lid0, splat(u32::MAX), x33, x36, x37, x32.wrapping_add(j as u32), x40, x41);
										t314[j] = vgetq_lane_u32::<0>(t316[0]);
									}
									t312 = core::mem::transmute::<[u32; 16], R<1>>(t314);
								} else {
									t312 = idffe0e454e53168f(l, lid0, t310, x33, x36, x37, t1, x40, x41);
								}
								let t317 = i6ec5470b6bc3ea64(l, lid0, t310, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x38, t1, x44, t312, x40, x41);
								t309 = R([vbslq_u32(t310[0], t317[0], t309[0])]);
							}
							{
								t309 = R([vbslq_u32(t311[0], t39[0], t309[0])]);
							}
							x65 = t309;
							let t318: R<1> = R([vandq_u32(live[0], x48[0])]);
							if any(&t318) {
								let t319 = splat(4u32);
								let t320: R<1> = R([vmulq_u32(t319[0], x65[0])]);
								let t321: R<1> = R([vaddq_u32(t320[0], t182[0])]);
								let t322: R<1> = R([vmulq_u32(t319[0], t321[0])]);
								let t323 = splat(384u32);
								let t324: R<1> = R([vaddq_u32(t323[0], t322[0])]);
								let t325 = ix_on(t318, t324);
								let t326 = ld_u32(x38 as *const u8, t325, 1);
								let t327: R<1> = R([vsubq_u32(t39[0], t326[0])]);
								let t328 = bits(&t318);
								if t328.count_ones() <= 2 {
									let t329 = core::mem::transmute::<R<2>, [u32; 32]>(x63);
									let t330 = core::mem::transmute::<R<1>, [u32; 16]>(x45);
									let t331 = core::mem::transmute::<R<1>, [u32; 16]>(x46);
									let t332 = core::mem::transmute::<R<1>, [u32; 16]>(t327);
									let mut t333 = t328;
									while t333 != 0 {
										let j = t333.trailing_zeros() as usize;
										t333 &= t333 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t329[16 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], t331[j], ((t332[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t334 = cat_w(lo(t327), Z1);
									ieada0311f9031904(l, lid0, t318, x63, x45, x46, t334);
								}
							}
							i53c3321317412bad(l, lid0, live, x63, x45, x58);
							let t335: R<1> = R([vandq_u32(live[0], x59[0])]);
							if any(&t335) {
								let t336: R<2>;
								let t337 = bits(&t335);
								if t337.count_ones() <= 2 {
									let mut t338 = [0u32; 32];
									let mut t339 = t337;
									while t339 != 0 {
										let j = t339.trailing_zeros() as usize;
										t339 &= t339 - 1;
										let t340 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t341: u64 = t340 as usize as u64;
										t338[j] = t341 as u32;
										t338[16 + j] = (t341 >> 32) as u32;
									}
									t336 = core::mem::transmute::<[u32; 32], R<2>>(t338);
								} else {
									let t342 = i3263a9b19f7c8ac8(l, lid0, t335, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t336 = splat64(t342 as usize as u64);
								}
								let t343 = i2227e7bd6620025f(l, lid0, t335, t0.as_ptr(), x33, x34, x35, x36, t34.as_ptr(), x37, x32, x44, x42);
								let t344: R<1> = R([vcneq_u32(t343[0], t39[0])]);
								let t345: R<1> = R([vshlq_u32(x43[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t346 = splat(1u32);
								let t347: R<1> = R([vaddq_u32(x45[0], t346[0])]);
								let t348: R<1> = R([vorrq_u32(t345[0], t347[0])]);
								ic31840a4f3210687(l, lid0, t335, t0.as_ptr(), x36, t34.as_ptr(), t336, x43, x60.as_mut_ptr() as *const u8, 0u32, x46, t344, t348);
							}
							let t349: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x58[0]), vreinterpretq_s32_u32(t188[0]))]);
							let t350: R<1> = R([vandq_u32(x59[0], t349[0])]);
							let t351: R<1> = R([vandq_u32(live[0], t350[0])]);
							{
								let t352: R<2>;
								let t353 = bits(&t351);
								if t353.count_ones() <= 2 {
									let mut t354 = [0u32; 32];
									let mut t355 = t353;
									while t355 != 0 {
										let j = t355.trailing_zeros() as usize;
										t355 &= t355 - 1;
										let t356 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t357: u64 = t356 as usize as u64;
										t354[j] = t357 as u32;
										t354[16 + j] = (t357 >> 32) as u32;
									}
									t352 = core::mem::transmute::<[u32; 32], R<2>>(t354);
								} else {
									let t358 = i3263a9b19f7c8ac8(l, lid0, t351, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t352 = splat64(t358 as usize as u64);
								}
								let t359: R<2>;
								let t360 = bits(&t351);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 32];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t364: u64 = t363 as usize as u64;
										t361[j] = t364 as u32;
										t361[16 + j] = (t364 >> 32) as u32;
									}
									t359 = core::mem::transmute::<[u32; 32], R<2>>(t361);
								} else {
									let t365 = i3263a9b19f7c8ac8(l, lid0, t351, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t359 = splat64(t365 as usize as u64);
								}
								let t366 = t359 + splat64(360u64);
								let t367 = lda_u32(t366, t351);
								i630d44daaa41e026(l, lid0, t351, t352, t367, x43, x63, x45);
							}
						}
					}
				}
			}
		}
	}
}

/// `sk_rank_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd5124d317ffe0d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i806af6f0df3264e7(l, lid0, live, x1);
	let t0 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	let t1 = i6891827c134aac41(l, lid0, live, x3);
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

/// `ix_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd9da8edf13e8ee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t1, 472);
	let t3 = splat(112u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = splat64(x0 as usize as u64);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t5, t4, 8u32);
	let t7 = splat(120u32);
	let t8: R<1> = R([vmulq_u32(x2[0], t7[0])]);
	res = R([vaddq_u32(t6[0], t8[0])]);
	return res;
}

