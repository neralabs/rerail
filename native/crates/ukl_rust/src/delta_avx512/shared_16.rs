//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bca83baae9f42bd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 352);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 352);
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
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t15, 352);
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
		let t29 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t28, 352);
		let t30 = ix_on(t26, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t30, 352);
		let t32 = t31 + splat64(1u64.wrapping_mul(4u64));
		let t33 = lda_u32(t32, t26);
		let t34: R<1> = R([t33[0]]);
		let t35 = t29 - cat_w(t34, Z1);
		t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t35[r], t25[r])));
	}
	if any(&t27) {
		let t36 = ix_on(t27, t0);
		let t37 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t36, 352);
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
			let t47 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t46, 352);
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
				let t60 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t59, 352);
				let t61 = ix_on(t57, t0);
				let t62 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t61, 352);
				let t63 = t62 + splat64(3u64.wrapping_mul(4u64));
				let t64 = lda_u32(t63, t57);
				let t65: R<1> = R([t64[0]]);
				let t66 = t60 - cat_w(t65, Z1);
				t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t66[r], t56[r])));
			}
			if any(&t58) {
				let t67 = ix_on(t58, t0);
				let t68 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t67, 352);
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
					let t77 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t76, 352);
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
						let t90 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t89, 352);
						let t91 = ix_on(t87, t0);
						let t92 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t91, 352);
						let t93 = t92 + splat64(5u64.wrapping_mul(4u64));
						let t94 = lda_u32(t93, t87);
						let t95: R<1> = R([t94[0]]);
						let t96 = t90 - cat_w(t95, Z1);
						t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], t96[r], t86[r])));
					}
					if any(&t88) {
						let t97 = ix_on(t88, t0);
						let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t97, 352);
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
							let t107 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t106, 352);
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
								let t120 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t119, 352);
								let t121 = ix_on(t117, t0);
								let t122 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t121, 352);
								let t123 = t122 + splat64(7u64.wrapping_mul(4u64));
								let t124 = lda_u32(t123, t117);
								let t125: R<1> = R([t124[0]]);
								let t126 = t120 - cat_w(t125, Z1);
								t116 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t126[r], t116[r])));
							}
							if any(&t118) {
								let t127 = ix_on(t118, t0);
								let t128 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t127, 352);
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
									let t137 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t136, 352);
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
										let t150 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t149, 352);
										let t151 = ix_on(t147, t0);
										let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t151, 352);
										let t153 = t152 + splat64(9u64.wrapping_mul(4u64));
										let t154 = lda_u32(t153, t147);
										let t155: R<1> = R([t154[0]]);
										let t156 = t150 - cat_w(t155, Z1);
										t146 = R(core::array::from_fn(|r| vbslq_u32(t147[0], t156[r], t146[r])));
									}
									if any(&t148) {
										let t157 = ix_on(t148, t0);
										let t158 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t157, 352);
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
											let t167 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t166, 352);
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
												let t180 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t179, 352);
												let t181 = ix_on(t177, t0);
												let t182 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t181, 352);
												let t183 = t182 + splat64(11u64.wrapping_mul(4u64));
												let t184 = lda_u32(t183, t177);
												let t185: R<1> = R([t184[0]]);
												let t186 = t180 - cat_w(t185, Z1);
												t176 = R(core::array::from_fn(|r| vbslq_u32(t177[0], t186[r], t176[r])));
											}
											if any(&t178) {
												let t187 = ix_on(t178, t0);
												let t188 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t187, 352);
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
													let t197 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t196, 352);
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
														let t210 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t209, 352);
														let t211 = ix_on(t207, t0);
														let t212 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t211, 352);
														let t213 = t212 + splat64(13u64.wrapping_mul(4u64));
														let t214 = lda_u32(t213, t207);
														let t215: R<1> = R([t214[0]]);
														let t216 = t210 - cat_w(t215, Z1);
														t206 = R(core::array::from_fn(|r| vbslq_u32(t207[0], t216[r], t206[r])));
													}
													if any(&t208) {
														let t217 = ix_on(t208, t0);
														let t218 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t217, 352);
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
															let t227 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t226, 352);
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
																let t240 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t239, 352);
																let t241 = ix_on(t237, t0);
																let t242 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t241, 352);
																let t243 = t242 + splat64(15u64.wrapping_mul(4u64));
																let t244 = lda_u32(t243, t237);
																let t245: R<1> = R([t244[0]]);
																let t246 = t240 - cat_w(t245, Z1);
																t236 = R(core::array::from_fn(|r| vbslq_u32(t237[0], t246[r], t236[r])));
															}
															if any(&t238) {
																let t247 = ix_on(t238, t0);
																let t248 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t247, 352);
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
																	let t257 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t256, 352);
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
																		let t270 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t269, 352);
																		let t271 = ix_on(t267, t0);
																		let t272 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t271, 352);
																		let t273 = t272 + splat64(17u64.wrapping_mul(4u64));
																		let t274 = lda_u32(t273, t267);
																		let t275: R<1> = R([t274[0]]);
																		let t276 = t270 - cat_w(t275, Z1);
																		t266 = R(core::array::from_fn(|r| vbslq_u32(t267[0], t276[r], t266[r])));
																	}
																	if any(&t268) {
																		let t277 = ix_on(t268, t0);
																		let t278 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t277, 352);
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
																			let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t286, 352);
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
																				let t300 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t299, 352);
																				let t301 = ix_on(t297, t0);
																				let t302 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t301, 352);
																				let t303 = t302 + splat64(19u64.wrapping_mul(4u64));
																				let t304 = lda_u32(t303, t297);
																				let t305: R<1> = R([t304[0]]);
																				let t306 = t300 - cat_w(t305, Z1);
																				t296 = R(core::array::from_fn(|r| vbslq_u32(t297[0], t306[r], t296[r])));
																			}
																			if any(&t298) {
																				let t307 = ix_on(t298, t0);
																				let t308 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t307, 352);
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
																					let t317 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t316, 352);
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
																						let t330 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t329, 352);
																						let t331 = ix_on(t327, t0);
																						let t332 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t331, 352);
																						let t333 = t332 + splat64(21u64.wrapping_mul(4u64));
																						let t334 = lda_u32(t333, t327);
																						let t335: R<1> = R([t334[0]]);
																						let t336 = t330 - cat_w(t335, Z1);
																						t326 = R(core::array::from_fn(|r| vbslq_u32(t327[0], t336[r], t326[r])));
																					}
																					if any(&t328) {
																						let t337 = ix_on(t328, t0);
																						let t338 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t337, 352);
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
																							let t347 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t346, 352);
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
																								let t360 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t359, 352);
																								let t361 = ix_on(t357, t0);
																								let t362 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t361, 352);
																								let t363 = t362 + splat64(23u64.wrapping_mul(4u64));
																								let t364 = lda_u32(t363, t357);
																								let t365: R<1> = R([t364[0]]);
																								let t366 = t360 - cat_w(t365, Z1);
																								t356 = R(core::array::from_fn(|r| vbslq_u32(t357[0], t366[r], t356[r])));
																							}
																							if any(&t358) {
																								let t367 = ix_on(t358, t0);
																								let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t367, 352);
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
																									let t377 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t376, 352);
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
																										let t390 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t389, 352);
																										let t391 = ix_on(t387, t0);
																										let t392 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t391, 352);
																										let t393 = t392 + splat64(25u64.wrapping_mul(4u64));
																										let t394 = lda_u32(t393, t387);
																										let t395: R<1> = R([t394[0]]);
																										let t396 = t390 - cat_w(t395, Z1);
																										t386 = R(core::array::from_fn(|r| vbslq_u32(t387[0], t396[r], t386[r])));
																									}
																									if any(&t388) {
																										let t397 = ix_on(t388, t0);
																										let t398 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t397, 352);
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
																											let t407 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t406, 352);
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
																												let t420 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t419, 352);
																												let t421 = ix_on(t417, t0);
																												let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t421, 352);
																												let t423 = t422 + splat64(27u64.wrapping_mul(4u64));
																												let t424 = lda_u32(t423, t417);
																												let t425: R<1> = R([t424[0]]);
																												let t426 = t420 - cat_w(t425, Z1);
																												t416 = R(core::array::from_fn(|r| vbslq_u32(t417[0], t426[r], t416[r])));
																											}
																											if any(&t418) {
																												let t427 = ix_on(t418, t0);
																												let t428 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t427, 352);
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
																													let t437 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t436, 352);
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
																														let t450 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t449, 352);
																														let t451 = ix_on(t447, t0);
																														let t452 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t451, 352);
																														let t453 = t452 + splat64(29u64.wrapping_mul(4u64));
																														let t454 = lda_u32(t453, t447);
																														let t455: R<1> = R([t454[0]]);
																														let t456 = t450 - cat_w(t455, Z1);
																														t446 = R(core::array::from_fn(|r| vbslq_u32(t447[0], t456[r], t446[r])));
																													}
																													if any(&t448) {
																														let t457 = ix_on(t448, t0);
																														let t458 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t457, 352);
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
																															let t467 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t466, 352);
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
																																let t480 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t479, 352);
																																let t481 = ix_on(t477, t0);
																																let t482 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t481, 352);
																																let t483 = t482 + splat64(31u64.wrapping_mul(4u64));
																																let t484 = lda_u32(t483, t477);
																																let t485: R<1> = R([t484[0]]);
																																let t486 = t480 - cat_w(t485, Z1);
																																t476 = R(core::array::from_fn(|r| vbslq_u32(t477[0], t486[r], t476[r])));
																															}
																															if any(&t478) {
																																let t487 = ix_on(t478, t0);
																																let t488 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t487, 352);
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
																																	let t497 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t496, 352);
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
																																		let t510 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t509, 352);
																																		let t511 = ix_on(t507, t0);
																																		let t512 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t511, 352);
																																		let t513 = t512 + splat64(33u64.wrapping_mul(4u64));
																																		let t514 = lda_u32(t513, t507);
																																		let t515: R<1> = R([t514[0]]);
																																		let t516 = t510 - cat_w(t515, Z1);
																																		t506 = R(core::array::from_fn(|r| vbslq_u32(t507[0], t516[r], t506[r])));
																																	}
																																	if any(&t508) {
																																		let t517 = ix_on(t508, t0);
																																		let t518 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t517, 352);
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
																																			let t527 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t526, 352);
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
																																				let t540 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t539, 352);
																																				let t541 = ix_on(t537, t0);
																																				let t542 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t541, 352);
																																				let t543 = t542 + splat64(35u64.wrapping_mul(4u64));
																																				let t544 = lda_u32(t543, t537);
																																				let t545: R<1> = R([t544[0]]);
																																				let t546 = t540 - cat_w(t545, Z1);
																																				t536 = R(core::array::from_fn(|r| vbslq_u32(t537[0], t546[r], t536[r])));
																																			}
																																			if any(&t538) {
																																				let t547 = ix_on(t538, t0);
																																				let t548 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t547, 352);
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
																																					let t557 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t556, 352);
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
																																						let t570 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t569, 352);
																																						let t571 = ix_on(t567, t0);
																																						let t572 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t571, 352);
																																						let t573 = t572 + splat64(37u64.wrapping_mul(4u64));
																																						let t574 = lda_u32(t573, t567);
																																						let t575: R<1> = R([t574[0]]);
																																						let t576 = t570 - cat_w(t575, Z1);
																																						t566 = R(core::array::from_fn(|r| vbslq_u32(t567[0], t576[r], t566[r])));
																																					}
																																					if any(&t568) {
																																						let t577 = ix_on(t568, t0);
																																						let t578 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t577, 352);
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
																																							let t587 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t586, 352);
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
																																								let t600 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t599, 352);
																																								let t601 = ix_on(t597, t0);
																																								let t602 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t601, 352);
																																								let t603 = t602 + splat64(39u64.wrapping_mul(4u64));
																																								let t604 = lda_u32(t603, t597);
																																								let t605: R<1> = R([t604[0]]);
																																								let t606 = t600 - cat_w(t605, Z1);
																																								t596 = R(core::array::from_fn(|r| vbslq_u32(t597[0], t606[r], t596[r])));
																																							}
																																							if any(&t598) {
																																								let t607 = ix_on(t598, t0);
																																								let t608 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t607, 352);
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

/// `house_adds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bdc0ff177fd1fe5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4: R<1> = R([vandq_u32(t0[0], x7[0])]);
			let mut t5: R<1> = x7;
			if any(&t4) {
				let t6: R<2>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 32];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[16 + j] = (t11 >> 32) as u32;
					}
					t6 = core::mem::transmute::<[u32; 32], R<2>>(t8);
				} else {
					let t12 = i9289edb44abadcb5(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<2>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 32];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[16 + j] = (t18 >> 32) as u32;
					}
					t13 = core::mem::transmute::<[u32; 32], R<2>>(t15);
				} else {
					t13 = ibe660331f38e0100(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = R([vbslq_u32(t4[0], t19[0], t5[0])]);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21: R<1> = R([vandq_u32(t0[0], x7[0])]);
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 16];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t29);
			} else {
				let t32 = i831f1dd950df02ec(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R([vcgtq_s32(vreinterpretq_s32_u32(t27[0]), vreinterpretq_s32_u32(t33[0]))]);
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34: R<1> = R([vandq_u32(t25[0], x10[0])]);
				let mut t35: R<1> = x10;
				if any(&t34) {
					let t36: R<2>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 32];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[16 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 32], R<2>>(t38);
					} else {
						let t42 = i4f183bad7316eb74(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<2>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 32];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[16 + j] = (t48 >> 32) as u32;
						}
						t43 = core::mem::transmute::<[u32; 32], R<2>>(t45);
					} else {
						t43 = ibe660331f38e0100(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = R([vbslq_u32(t34[0], t49[0], t35[0])]);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t25[0], x10[0])]);
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
			let t53: R<1> = R([vandq_u32(t25[0], live[0])]);
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = R([vandq_u32(t25[0], live[0])]);
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t56: R<2>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 32];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t56 = ibe660331f38e0100(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = splat(x4);
				let t63 = i98612c1abeff0a00(l, lid0, live, x0, t62, 0u32, t56);
				x13 = ic4212d2e419de5ad(l, lid0, live, t63.as_ptr() as *const u8, 0u32);
				let mut t64 = live;
				loop {
					let t65 = splat(4294967295u32);
					let t66: R<1> = R([vcneq_u32(x13[0], t65[0])]);
					t64 = R([vandq_u32(t64[0], t66[0])]);
					if !any(&t64) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t67: R<1> = R([vandq_u32(t64[0], x14[0])]);
						let mut t68: R<1> = x14;
						if any(&t67) {
							let t69 = splat(x4);
							let t70 = splat(x15);
							let t71 = i1c165f4b51a4f777(l, lid0, t67, x0, t69, x13, t70);
							let t72: R<2>;
							let t73 = bits(&t67);
							if t73.count_ones() <= 2 {
								let mut t74 = [0u32; 32];
								let mut t75 = t73;
								while t75 != 0 {
									let j = t75.trailing_zeros() as usize;
									t75 &= t75 - 1;
									let t76 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t77: u64 = t76 as u64;
									t74[j] = t77 as u32;
									t74[16 + j] = (t77 >> 32) as u32;
								}
								t72 = core::mem::transmute::<[u32; 32], R<2>>(t74);
							} else {
								t72 = ibe660331f38e0100(l, lid0, t67, x1, x5, x15);
							}
							let t78 = eq64(t71, t72);
							t68 = R([vbslq_u32(t67[0], t78[0], t68[0])]);
						}
						x14 = t68;
						let t79 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t80: R<1> = R([vandq_u32(t64[0], x14[0])]);
					{
						let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t80[0], t81[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
					let t82: R<1> = R([vandq_u32(t64[0], live[0])]);
					x13 = ic4212d2e419de5ad(l, lid0, t82, t63.as_ptr() as *const u8, 0u32);
					t64 = R([vandq_u32(t64[0], live[0])]);
				}
				if any(&live) {
					let t83 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t83[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bdd1b4523bec06e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if ((x1) == (4294967295u32)) {
		t0 = Z1;
	} else {
		let t1 = i43d92abf1617c067(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		t0 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
	}
	res = t0;
	return res;
}

/// `ch_rules`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4beacd899905866e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6753cef51633a2d(l, lid0, live, a0);
	let t1: u32;
	if ((t0) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		let t2 = if6753cef51633a2d(l, lid0, live, a0);
		t1 = ieaeec7616aa14f91(l, lid0, live, x0, t2);
	}
	res = t1;
	return res;
}

/// `delta_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c2ae06c35142095(l: &Launch, lid0: u32, arg5: *const u8, ph: &PhaseP, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = ie2465308462b2f60(l, lid0, arg5, ph);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `refs_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c36ad9d96b32c2b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i68b20ff2edf0268e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i68b20ff2edf0268e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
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

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c386a6251734ddd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 80]; 16] {
	let mut x3 = [[0u8; 80]; 16];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = i8a9b378795c53f91(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = id34d1959d14d670f(l, lid0, live, x0b, x0i);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words1(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<1>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i096028717b329210(l, lid0, t5, x2);
		}
		let t17 = words1(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<1>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i6561659770e00fcd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(280)), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = id017bc112202c333(l, lid0, t5, x0b, x0i, t19);
		}
		let t26 = words1(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = ix_on(t5, t2);
		let t28 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t27, 80);
		let t29: R<1>;
		let t30 = bits(&t5);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t32 = [0u32; 16];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
		} else {
			t29 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t35: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t36 = words1(t2);
		stj_u32(t5, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		let t37 = x2 + splat64(344u64);
		let t38: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = words1(t2);
		stj_u32(t5, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t40[j] as usize * 80));
		let t41 = x2 + splat64(348u64);
		let t42: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
		let t44 = words1(t2);
		stj_u32(t5, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t44[j] as usize * 80));
		let t45 = x2 + splat64(344u64);
		let t46: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t47 = t45 + splat64(48u64);
		let t48: [usize; 16] = core::array::from_fn(|j| t46[j].wrapping_add(48u64 as u64 as usize));
		let t49 = words1(t2);
		stj_u64(t5, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t49[j] as usize * 80));
		let t50 = splat64(0u64);
		let t51 = words1(t2);
		stj_u64(t5, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t51[j] as usize * 80));
		let t52 = Z1;
		let t53 = words1(t2);
		stj_u32(t5, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t53[j] as usize * 80));
		let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t5);
		for j in 0..16 { if t54[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t55 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t56 = words1(t2);
		stj_u8(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t56[j] as usize * 80));
		let t57 = x2 + splat64(336u64);
		let t58: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words1(t2);
		stj_u64(live, t60, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t61[j] as usize * 80));
		let t62 = x2 + splat64(344u64);
		let t63: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t64 = ldj_u64(|j| (t63[j] as *const u8) as *const u8);
		let t65 = x2 + t64;
		let t66 = words1(t2);
		stj_u64(live, t65, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t66[j] as usize * 80));
		let t67 = x2 + splat64(352u64);
		let t68: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
		let t70 = x2 + t69;
		let t71 = words1(t2);
		stj_u64(live, t70, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 80));
		let t72 = ix_on(live, t2);
		let t73 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t72, 80);
		let t74: R<1>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
			let mut t77 = [0u32; 16];
			let mut t78 = t75;
			while t78 != 0 {
				let j = t78.trailing_zeros() as usize;
				t78 &= t78 - 1;
				let t79 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8);
				t77[j] = t79;
			}
			t74 = core::mem::transmute::<[u32; 16], R<1>>(t77);
		} else {
			t74 = i802454d4e888592b(l, lid0, live, t73);
		}
		let t80 = words1(t2);
		stj_u32(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t80[j] as usize * 80));
		let t81 = x2 + splat64(444u64);
		let t82: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
		let t84 = words1(t2);
		stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t84[j] as usize * 80));
		let t85 = ix_on(live, t2);
		let t86 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t85, 80);
		let t87 = Z1;
		let t88: R<1> = R([vcneq_u32(t86[0], t87[0])]);
		let t89 = x2 + splat64(392u64);
		let t90: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t91 = ldj_u64(|j| (t90[j] as *const u8) as *const u8);
		let t92 = ne64(t91, splat64(0u64));
		let t93: R<1> = R([vandq_u32(t88[0], t92[0])]);
		let mut t94 = Z2;
		let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
		let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
		{
			let t97 = x2 + splat64(392u64);
			let t98: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = x2 + t99;
			t94 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t100[r], t94[r])));
		}
		{
			let t101 = splat64(0u64);
			t94 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t101[r], t94[r])));
		}
		let t102 = words1(t2);
		stj_u64(live, t94, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t102[j] as usize * 80));
		let t103: R<1>;
		let t104 = bits(&live);
		if t104.count_ones() <= 2 {
			let t105 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t106 = [0u32; 16];
			let mut t107 = t104;
			while t107 != 0 {
				let j = t107.trailing_zeros() as usize;
				t107 &= t107 - 1;
				let t108 = i5d1a84841b8001f0(l, lid0, splat(u32::MAX), ((t105[16 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
				t106[j] = t108;
			}
			t103 = core::mem::transmute::<[u32; 16], R<1>>(t106);
		} else {
			t103 = i4bc8ee0a7dc30743(l, lid0, live, x2);
		}
		let t109 = words1(t2);
		stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t109[j] as usize * 80));
		let t110 = ix_on(live, t2);
		let t111 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t110, 80);
		let t112 = t111 + splat64(4u64);
		let t113 = lda_u32(t112, live);
		let t114 = splat(64u32);
		let t115: R<1> = R([vandq_u32(t113[0], t114[0])]);
		let t116: R<1> = R([vcneq_u32(t115[0], t87[0])]);
		let mut t117 = Z1;
		let t118: R<1> = R([vandq_u32(live[0], t116[0])]);
		let t119: R<1> = R([vbicq_u32(live[0], t116[0])]);
		if any(&t118) {
			let t120 = ix_on(t118, t2);
			let t121 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t120, 80);
			let t122 = t121 + splat64(208u64);
			let t123 = lda_u32(t122, t118);
			t117 = R([vbslq_u32(t118[0], t123[0], t117[0])]);
		}
		{
			let t124 = splat(4294967295u32);
			t117 = R([vbslq_u32(t119[0], t124[0], t117[0])]);
		}
		let t125 = words1(t2);
		stj_u32(live, t117, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t125[j] as usize * 80));
		let t126 = x2 + splat64(432u64);
		let t127: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t128 = ldj_u32(|j| (t127[j] as *const u8) as *const u8);
		let t129 = words1(t2);
		stj_u32(live, t128, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t129[j] as usize * 80));
		let t130 = x2 + splat64(436u64);
		let t131: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t132 = ldj_u32(|j| (t131[j] as *const u8) as *const u8);
		let t133 = words1(t2);
		stj_u32(live, t132, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t133[j] as usize * 80));
		let t134 = x2 + splat64(432u64);
		let t135: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t136 = t134 + splat64(48u64);
		let t137: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(48u64 as u64 as usize));
		let t138 = words1(t2);
		stj_u64(live, t136, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t138[j] as usize * 80));
		let t139 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t139[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c45e0c127cd484a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = i65f01237e77b6446(l, lid0, live, x0, t1, t2);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c7764cc3039627b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x6, mut x7, mut x13] = [Z1; 4];
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x4 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x5 = i5a80ed28d084395f(l, lid0, live, x0, x1, x2, x4);
	let t0 = splat(8u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	x7 = R([vsubq_u32(x3[0], x6[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x5[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic98fe408eba121a3(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, 1u32);
				t10[j] = t12;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t5 = i7951f63b382b448e(l, lid0, live, x0, x1, x2, 1u32);
		}
		let t13 = splat(1u32);
		let t14: R<1> = R([vceqq_u32(t5[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t17: R<1>;
			let t18 = bits(&t15);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t16);
				let mut t23 = [0u32; 16];
				let mut t24 = t18;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ia70517574e3027a4(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, 2u32, t22[j]);
					t23[j] = t25;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				t17 = ia1e885140369b3a9(l, lid0, t15, x0, x1, x2, 2u32, t16);
			}
			let t26 = splat(1023u32);
			let t27: R<1> = R([vandq_u32(x6[0], t26[0])]);
			x8 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t15)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t17)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(8u32))));
			let t28 = splat(7u32);
			let t29: R<1> = R([vsubq_u32(t28[0], x7[0])]);
			let t30: R<1> = R([vmulq_u32(t29[0], t0[0])]);
			let t31: R<1> = R([t30[0]]);
			let t32 = shrv64(splat64(!0u64), t31);
			x9 = t32 & splat64(!255u64);
			x8 = x8 & x9;
			x10 = R(core::array::from_fn(|r| vmvnq_u32(x8[r])));
			let t33 = x10 & splat64(9187201950435737471u64);
			let t34 = t33 + splat64(9187201950435737471u64);
			let t35 = t34 | x10;
			let t36 = !t35;
			x11 = t36 & splat64(9259542123273814144u64);
			let t37 = x11 & x9;
			let t38 = eq64(t37, splat64(0u64));
			let t39: R<1> = R([vandq_u32(t15[0], t38[0])]);
			if any(&t39) {
				let t40 = x8 & splat64(71777214294589695u64);
				let t41 = shr64(x8, 8u64 as u32);
				let t42 = t41 & splat64(71777214294589695u64);
				let t43 = t40 + t42;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t43[r], x8[r])));
				let t44 = x8 & splat64(281470681808895u64);
				let t45 = shr64(x8, 16u64 as u32);
				let t46 = t45 & splat64(281470681808895u64);
				let t47 = t44 + t46;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t47[r], x8[r])));
				let t48 = splat(4294967295u32);
				let t49: R<1> = R([vandq_u32(x8[0], t48[0])]);
				let t50 = shr64(x8, 32u64 as u32);
				let t51 = cat_w(t49, Z1) + t50;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t51[r], x8[r])));
				let t52 = x5 + x8;
				let t53: R<1> = R([t52[0]]);
				res = R([vbslq_u32(t39[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
		}
		if any(&live) {
			x12 = x5;
			x13 = R([vaddq_u32(x6[0], t13[0])]);
			let mut t54 = live;
			loop {
				let t55: R<1> = R([vcleq_u32(x13[0], x3[0])]);
				t54 = R([vandq_u32(t54[0], t55[0])]);
				if !any(&t54) { break; }
				let t56: R<2>;
				let t57 = bits(&t54);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let mut t62 = [0u32; 32];
					let mut t63 = t57;
					while t63 != 0 {
						let j = t63.trailing_zeros() as usize;
						t63 &= t63 - 1;
						let t64 = ie399122d2f4d2098(l, lid0, splat(u32::MAX), ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, 1u32, t61[j]);
						let t65: u64 = t64;
						t62[j] = t65 as u32;
						t62[16 + j] = (t65 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t62);
				} else {
					t56 = i0bb0968b045de74f(l, lid0, t54, x0, x1, x2, 1u32, x13);
				}
				let t66 = x12 + t56;
				x12 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t66[r], x12[r])));
				let t67: R<1> = R([vandq_u32(t54[0], live[0])]);
				let t68: R<1> = R([vaddq_u32(x13[0], t13[0])]);
				let t69 = x13;
				x13 = t68;
			}
			let t70: R<1> = R([x12[0]]);
			res = R([vbslq_u32(live[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `enc_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c95f01046b41b33(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = i309412617593cc5f(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cd8e68a7e862582(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 80]; 16] {
	let mut x3 = [[0u8; 80]; 16];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = iede743ebd9b24640(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let t2 = splat64(t1 as usize as u64);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t4[j] as usize * 80));
	let t5 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t8 = words1(t3);
		stj_u8(t6, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = words1(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t11[j] as usize * 80));
		let t12: R<1>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			t12 = i096028717b329210(l, lid0, t6, x2);
		}
		let t18 = words1(t3);
		stj_u32(t6, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t18[j] as usize * 80));
		let t19 = ix_on(t6, t3);
		let t20 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t19, 80);
		let t21: R<1>;
		let t22 = bits(&t6);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i6561659770e00fcd(l, lid0, splat(u32::MAX), x0, t23[j]);
				t24[j] = t26;
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t21 = iae1500f9b5df5562(l, lid0, t6, x0, t20);
		}
		let t27 = words1(t3);
		stj_u32(t6, t21, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = ix_on(t6, t3);
		let t29 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t28, 80);
		let t30: R<1>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t33 = [0u32; 16];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 16], R<1>>(t33);
		} else {
			t30 = ifffd04008e69d207(l, lid0, t6, x2);
		}
		let t36: R<1> = R([vaddq_u32(t29[0], t30[0])]);
		let t37 = words1(t3);
		stj_u32(t6, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = x2 + splat64(344u64);
		let t39: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
		let t41 = words1(t3);
		stj_u32(t6, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t41[j] as usize * 80));
		let t42 = x2 + splat64(348u64);
		let t43: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = words1(t3);
		stj_u32(t6, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t45[j] as usize * 80));
		let t46 = x2 + splat64(344u64);
		let t47: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t48 = t46 + splat64(48u64);
		let t49: [usize; 16] = core::array::from_fn(|j| t47[j].wrapping_add(48u64 as u64 as usize));
		let t50 = words1(t3);
		stj_u64(t6, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t50[j] as usize * 80));
		let t51 = splat64(0u64);
		let t52 = words1(t3);
		stj_u64(t6, t51, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t52[j] as usize * 80));
		let t53 = Z1;
		let t54 = words1(t3);
		stj_u32(t6, t53, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t54[j] as usize * 80));
		let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
		for j in 0..16 { if t55[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t56 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t57 = words1(t3);
		stj_u8(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t57[j] as usize * 80));
		let t58 = x2 + splat64(336u64);
		let t59: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61 = x2 + t60;
		let t62 = words1(t3);
		stj_u64(live, t61, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 80));
		let t63 = x2 + splat64(344u64);
		let t64: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words1(t3);
		stj_u64(live, t66, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t67[j] as usize * 80));
		let t68 = x2 + splat64(352u64);
		let t69: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = x2 + t70;
		let t72 = words1(t3);
		stj_u64(live, t71, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 80));
		let t73 = ix_on(live, t3);
		let t74 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t73, 80);
		let t75: R<1>;
		let t76 = bits(&live);
		if t76.count_ones() <= 2 {
			let t77 = core::mem::transmute::<R<2>, [u32; 32]>(t74);
			let mut t78 = [0u32; 16];
			let mut t79 = t76;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8);
				t78[j] = t80;
			}
			t75 = core::mem::transmute::<[u32; 16], R<1>>(t78);
		} else {
			t75 = i802454d4e888592b(l, lid0, live, t74);
		}
		let t81 = words1(t3);
		stj_u32(live, t75, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t81[j] as usize * 80));
		let t82 = x2 + splat64(444u64);
		let t83: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
		let t85 = words1(t3);
		stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 80));
		let t86 = ix_on(live, t3);
		let t87 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t86, 80);
		let t88 = Z1;
		let t89: R<1> = R([vcneq_u32(t87[0], t88[0])]);
		let t90 = x2 + splat64(392u64);
		let t91: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
		let t93 = ne64(t92, splat64(0u64));
		let t94: R<1> = R([vandq_u32(t89[0], t93[0])]);
		let mut t95 = Z2;
		let t96: R<1> = R([vandq_u32(live[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(live[0], t94[0])]);
		{
			let t98 = x2 + splat64(392u64);
			let t99: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t100 = ldj_u64(|j| (t99[j] as *const u8) as *const u8);
			let t101 = x2 + t100;
			t95 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t101[r], t95[r])));
		}
		{
			let t102 = splat64(0u64);
			t95 = R(core::array::from_fn(|r| vbslq_u32(t97[0], t102[r], t95[r])));
		}
		let t103 = words1(t3);
		stj_u64(live, t95, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t103[j] as usize * 80));
		let t104: R<1>;
		let t105 = bits(&live);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t107 = [0u32; 16];
			let mut t108 = t105;
			while t108 != 0 {
				let j = t108.trailing_zeros() as usize;
				t108 &= t108 - 1;
				let t109 = i5d1a84841b8001f0(l, lid0, splat(u32::MAX), ((t106[16 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
				t107[j] = t109;
			}
			t104 = core::mem::transmute::<[u32; 16], R<1>>(t107);
		} else {
			t104 = i4bc8ee0a7dc30743(l, lid0, live, x2);
		}
		let t110 = words1(t3);
		stj_u32(live, t104, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t110[j] as usize * 80));
		let t111 = ix_on(live, t3);
		let t112 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t111, 80);
		let t113 = t112 + splat64(4u64);
		let t114 = lda_u32(t113, live);
		let t115 = splat(64u32);
		let t116: R<1> = R([vandq_u32(t114[0], t115[0])]);
		let t117: R<1> = R([vcneq_u32(t116[0], t88[0])]);
		let mut t118 = Z1;
		let t119: R<1> = R([vandq_u32(live[0], t117[0])]);
		let t120: R<1> = R([vbicq_u32(live[0], t117[0])]);
		if any(&t119) {
			let t121 = ix_on(t119, t3);
			let t122 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t121, 80);
			let t123 = t122 + splat64(208u64);
			let t124 = lda_u32(t123, t119);
			t118 = R([vbslq_u32(t119[0], t124[0], t118[0])]);
		}
		{
			let t125 = splat(4294967295u32);
			t118 = R([vbslq_u32(t120[0], t125[0], t118[0])]);
		}
		let t126 = words1(t3);
		stj_u32(live, t118, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t126[j] as usize * 80));
		let t127 = x2 + splat64(432u64);
		let t128: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t129 = ldj_u32(|j| (t128[j] as *const u8) as *const u8);
		let t130 = words1(t3);
		stj_u32(live, t129, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t130[j] as usize * 80));
		let t131 = x2 + splat64(436u64);
		let t132: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t133 = ldj_u32(|j| (t132[j] as *const u8) as *const u8);
		let t134 = words1(t3);
		stj_u32(live, t133, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t134[j] as usize * 80));
		let t135 = x2 + splat64(432u64);
		let t136: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t137 = t135 + splat64(48u64);
		let t138: [usize; 16] = core::array::from_fn(|j| t136[j].wrapping_add(48u64 as u64 as usize));
		let t139 = words1(t3);
		stj_u64(live, t137, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t139[j] as usize * 80));
		let t140 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t140[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_tape_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d130d3eda4770ac(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = i39ebe0d756f7c315(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = i2445cfe93a9ad28d(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `wv_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3cd62bba24abb0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if ((x1) == (1u32)) {
		res = splat(x2);
		return res;
	}
	if ((x1) == (2u32)) {
		res = i1f4661caf739351b(l, lid0, live, x0, x2);
		return res;
	}
	if ((x1) == (3u32)) {
		res = Z1;
		return res;
	}
	res = splat(4294967295u32);
	return res;
}

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d4e75b9d966e1fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia06207cca3d79ae0(l, lid0, live, x0, x1, x2);
	let t1 = i43d92abf1617c067(l, lid0, live, x0, t0);
	let t2 = splat(x2);
	let t3 = splat(x3);
	res = i6f65989250b28feb(l, lid0, live, t1.as_ptr() as *const u8, 0u32, t2, t3);
	return res;
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `order_seal_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ddd57e306521b07(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i0b0e7120458873c4(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i0b0e7120458873c4(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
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

/// `sk_atomic_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e74f101ef69788a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z1);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6: R<1> = R([vandq_u32(x1[0], t5[0])]);
	let t7 = splat(8u32);
	x4 = R([vmulq_u32(t7[0], t6[0])]);
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = R([vandq_u32(t8[0], t9[0])]);
		if !any(&t8) { break; }
		let t10: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31)))))]);
		let t11 = splat(255u32);
		let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
		let t13: R<1> = R([vcgeq_u32(t12[0], x2[0])]);
		let t14: R<1> = R([vandq_u32(t8[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(t11[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t17: R<1> = R([vmvnq_u32(t16[0])]);
			let t18: R<1> = R([vandq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vshlq_u32(x2[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t20: R<1> = R([vorrq_u32(t18[0], t19[0])]);
			x6 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t15)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x3)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x5)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t20)))));
			let t21: R<1> = R([vceqq_u32(x6[0], x5[0])]);
			let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t23: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
}

/// `st_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7f85ed6c92bde8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t6 = splat(255u32);
	res = R([vandq_u32(t5[0], t6[0])]);
	return res;
}

/// `wave_semi_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e94827f278ee96f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i2bd7fce4ae1c4a5d(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i2bd7fce4ae1c4a5d(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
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

/// `side_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecaf2ebb6448d25(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `probe_of_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4edd2b09958ea7ad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>) -> [[u8; 352]; 16] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 352]; 16] = [[0u8; 352]; 16];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1: R<1> = R([vcltq_u32(t0[0], x4[0])]);
		let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
		if !any(&t2) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat64(x5);
	let t5 = i3d5846c5b67d5660(l, lid0, live, x0, x1, x2, x3, t4, x4);
	for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f183bad7316eb74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

