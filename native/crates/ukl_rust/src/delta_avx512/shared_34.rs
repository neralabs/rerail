//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia43dcb8c7dd551cf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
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
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	{
		let t15 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], res[r])));
		live = R([vbicq_u32(live[0], t14[0])]);
	}
	if any(&live) {
		let t16 = ix_on(live, t0);
		let t17 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t16, 208);
		let t18 = t17 + splat64(0u64.wrapping_mul(4u64));
		let t19 = lda_u32(t18, live);
		let t20 = x2 + splat64(16u64);
		let t21: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t22 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t23 = shr64(t22, 32u64 as u32);
		let t24: R<1> = R([t23[0]]);
		let t25: R<1> = R([vceqq_u32(t19[0], t24[0])]);
		let mut t26 = Z2;
		let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
		if any(&t27) {
			let t29 = ix_on(t27, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 208);
			let t31 = ix_on(t27, t0);
			let t32 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t31, 208);
			let t33 = t32 + splat64(1u64.wrapping_mul(4u64));
			let t34 = lda_u32(t33, t27);
			let t35: R<1> = R([t34[0]]);
			let t36 = t30 - cat_w(t35, Z1);
			t26 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t36[r], t26[r])));
		}
		if any(&t28) {
			let t37 = ix_on(t28, t0);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t37, 208);
			let t39 = t38 + splat64(0u64.wrapping_mul(4u64));
			let t40 = lda_u32(t39, t28);
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			let mut t43 = Z2;
			let t44: R<1> = R([vandq_u32(t28[0], t42[0])]);
			let t45: R<1> = R([vbicq_u32(t28[0], t42[0])]);
			{
				let t46 = splat64(0u64);
				t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
			}
			if any(&t45) {
				let t47 = ix_on(t45, t0);
				let t48 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t47, 208);
				let t49 = t48 + splat64(2u64.wrapping_mul(4u64));
				let t50 = lda_u32(t49, t45);
				let t51 = x2 + splat64(16u64);
				let t52: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
				let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
				let t54 = shr64(t53, 32u64 as u32);
				let t55: R<1> = R([t54[0]]);
				let t56: R<1> = R([vceqq_u32(t50[0], t55[0])]);
				let mut t57 = Z2;
				let t58: R<1> = R([vandq_u32(t45[0], t56[0])]);
				let t59: R<1> = R([vbicq_u32(t45[0], t56[0])]);
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t60, 208);
					let t62 = ix_on(t58, t0);
					let t63 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t62, 208);
					let t64 = t63 + splat64(3u64.wrapping_mul(4u64));
					let t65 = lda_u32(t64, t58);
					let t66: R<1> = R([t65[0]]);
					let t67 = t61 - cat_w(t66, Z1);
					t57 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t67[r], t57[r])));
				}
				if any(&t59) {
					let t68 = ix_on(t59, t0);
					let t69 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t68, 208);
					let t70 = t69 + splat64(2u64.wrapping_mul(4u64));
					let t71 = lda_u32(t70, t59);
					let t72: R<1> = R([vceqq_u32(t71[0], t41[0])]);
					let mut t73 = Z2;
					let t74: R<1> = R([vandq_u32(t59[0], t72[0])]);
					let t75: R<1> = R([vbicq_u32(t59[0], t72[0])]);
					{
						let t76 = splat64(0u64);
						t73 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t76[r], t73[r])));
					}
					if any(&t75) {
						let t77 = ix_on(t75, t0);
						let t78 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t77, 208);
						let t79 = t78 + splat64(4u64.wrapping_mul(4u64));
						let t80 = lda_u32(t79, t75);
						let t81 = x2 + splat64(16u64);
						let t82: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
						let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
						let t84 = shr64(t83, 32u64 as u32);
						let t85: R<1> = R([t84[0]]);
						let t86: R<1> = R([vceqq_u32(t80[0], t85[0])]);
						let mut t87 = Z2;
						let t88: R<1> = R([vandq_u32(t75[0], t86[0])]);
						let t89: R<1> = R([vbicq_u32(t75[0], t86[0])]);
						if any(&t88) {
							let t90 = ix_on(t88, t0);
							let t91 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t90, 208);
							let t92 = ix_on(t88, t0);
							let t93 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t92, 208);
							let t94 = t93 + splat64(5u64.wrapping_mul(4u64));
							let t95 = lda_u32(t94, t88);
							let t96: R<1> = R([t95[0]]);
							let t97 = t91 - cat_w(t96, Z1);
							t87 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t97[r], t87[r])));
						}
						if any(&t89) {
							let t98 = ix_on(t89, t0);
							let t99 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t98, 208);
							let t100 = t99 + splat64(4u64.wrapping_mul(4u64));
							let t101 = lda_u32(t100, t89);
							let t102: R<1> = R([vceqq_u32(t101[0], t41[0])]);
							let mut t103 = Z2;
							let t104: R<1> = R([vandq_u32(t89[0], t102[0])]);
							let t105: R<1> = R([vbicq_u32(t89[0], t102[0])]);
							{
								let t106 = splat64(0u64);
								t103 = R(core::array::from_fn(|r| vbslq_u32(t104[0], t106[r], t103[r])));
							}
							if any(&t105) {
								let t107 = ix_on(t105, t0);
								let t108 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t107, 208);
								let t109 = t108 + splat64(6u64.wrapping_mul(4u64));
								let t110 = lda_u32(t109, t105);
								let t111 = x2 + splat64(16u64);
								let t112: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
								let t113 = ldj_u64(|j| (t112[j] as *const u8) as *const u8);
								let t114 = shr64(t113, 32u64 as u32);
								let t115: R<1> = R([t114[0]]);
								let t116: R<1> = R([vceqq_u32(t110[0], t115[0])]);
								let mut t117 = Z2;
								let t118: R<1> = R([vandq_u32(t105[0], t116[0])]);
								let t119: R<1> = R([vbicq_u32(t105[0], t116[0])]);
								if any(&t118) {
									let t120 = ix_on(t118, t0);
									let t121 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t120, 208);
									let t122 = ix_on(t118, t0);
									let t123 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t122, 208);
									let t124 = t123 + splat64(7u64.wrapping_mul(4u64));
									let t125 = lda_u32(t124, t118);
									let t126: R<1> = R([t125[0]]);
									let t127 = t121 - cat_w(t126, Z1);
									t117 = R(core::array::from_fn(|r| vbslq_u32(t118[0], t127[r], t117[r])));
								}
								if any(&t119) {
									let t128 = ix_on(t119, t0);
									let t129 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t128, 208);
									let t130 = t129 + splat64(6u64.wrapping_mul(4u64));
									let t131 = lda_u32(t130, t119);
									let t132: R<1> = R([vceqq_u32(t131[0], t41[0])]);
									let mut t133 = Z2;
									let t134: R<1> = R([vandq_u32(t119[0], t132[0])]);
									let t135: R<1> = R([vbicq_u32(t119[0], t132[0])]);
									{
										let t136 = splat64(0u64);
										t133 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t136[r], t133[r])));
									}
									if any(&t135) {
										let t137 = ix_on(t135, t0);
										let t138 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t137, 208);
										let t139 = t138 + splat64(8u64.wrapping_mul(4u64));
										let t140 = lda_u32(t139, t135);
										let t141 = x2 + splat64(16u64);
										let t142: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
										let t143 = ldj_u64(|j| (t142[j] as *const u8) as *const u8);
										let t144 = shr64(t143, 32u64 as u32);
										let t145: R<1> = R([t144[0]]);
										let t146: R<1> = R([vceqq_u32(t140[0], t145[0])]);
										let mut t147 = Z2;
										let t148: R<1> = R([vandq_u32(t135[0], t146[0])]);
										let t149: R<1> = R([vbicq_u32(t135[0], t146[0])]);
										if any(&t148) {
											let t150 = ix_on(t148, t0);
											let t151 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t150, 208);
											let t152 = ix_on(t148, t0);
											let t153 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t152, 208);
											let t154 = t153 + splat64(9u64.wrapping_mul(4u64));
											let t155 = lda_u32(t154, t148);
											let t156: R<1> = R([t155[0]]);
											let t157 = t151 - cat_w(t156, Z1);
											t147 = R(core::array::from_fn(|r| vbslq_u32(t148[0], t157[r], t147[r])));
										}
										if any(&t149) {
											let t158 = ix_on(t149, t0);
											let t159 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t158, 208);
											let t160 = t159 + splat64(8u64.wrapping_mul(4u64));
											let t161 = lda_u32(t160, t149);
											let t162: R<1> = R([vceqq_u32(t161[0], t41[0])]);
											let mut t163 = Z2;
											let t164: R<1> = R([vandq_u32(t149[0], t162[0])]);
											let t165: R<1> = R([vbicq_u32(t149[0], t162[0])]);
											{
												let t166 = splat64(0u64);
												t163 = R(core::array::from_fn(|r| vbslq_u32(t164[0], t166[r], t163[r])));
											}
											if any(&t165) {
												let t167 = ix_on(t165, t0);
												let t168 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t167, 208);
												let t169 = t168 + splat64(10u64.wrapping_mul(4u64));
												let t170 = lda_u32(t169, t165);
												let t171 = x2 + splat64(16u64);
												let t172: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
												let t173 = ldj_u64(|j| (t172[j] as *const u8) as *const u8);
												let t174 = shr64(t173, 32u64 as u32);
												let t175: R<1> = R([t174[0]]);
												let t176: R<1> = R([vceqq_u32(t170[0], t175[0])]);
												let mut t177 = Z2;
												let t178: R<1> = R([vandq_u32(t165[0], t176[0])]);
												let t179: R<1> = R([vbicq_u32(t165[0], t176[0])]);
												if any(&t178) {
													let t180 = ix_on(t178, t0);
													let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t180, 208);
													let t182 = ix_on(t178, t0);
													let t183 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t182, 208);
													let t184 = t183 + splat64(11u64.wrapping_mul(4u64));
													let t185 = lda_u32(t184, t178);
													let t186: R<1> = R([t185[0]]);
													let t187 = t181 - cat_w(t186, Z1);
													t177 = R(core::array::from_fn(|r| vbslq_u32(t178[0], t187[r], t177[r])));
												}
												if any(&t179) {
													let t188 = ix_on(t179, t0);
													let t189 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t188, 208);
													let t190 = t189 + splat64(10u64.wrapping_mul(4u64));
													let t191 = lda_u32(t190, t179);
													let t192: R<1> = R([vceqq_u32(t191[0], t41[0])]);
													let mut t193 = Z2;
													let t194: R<1> = R([vandq_u32(t179[0], t192[0])]);
													let t195: R<1> = R([vbicq_u32(t179[0], t192[0])]);
													{
														let t196 = splat64(0u64);
														t193 = R(core::array::from_fn(|r| vbslq_u32(t194[0], t196[r], t193[r])));
													}
													if any(&t195) {
														let t197 = ix_on(t195, t0);
														let t198 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t197, 208);
														let t199 = t198 + splat64(12u64.wrapping_mul(4u64));
														let t200 = lda_u32(t199, t195);
														let t201 = x2 + splat64(16u64);
														let t202: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
														let t203 = ldj_u64(|j| (t202[j] as *const u8) as *const u8);
														let t204 = shr64(t203, 32u64 as u32);
														let t205: R<1> = R([t204[0]]);
														let t206: R<1> = R([vceqq_u32(t200[0], t205[0])]);
														let mut t207 = Z2;
														let t208: R<1> = R([vandq_u32(t195[0], t206[0])]);
														let t209: R<1> = R([vbicq_u32(t195[0], t206[0])]);
														if any(&t208) {
															let t210 = ix_on(t208, t0);
															let t211 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t210, 208);
															let t212 = ix_on(t208, t0);
															let t213 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t212, 208);
															let t214 = t213 + splat64(13u64.wrapping_mul(4u64));
															let t215 = lda_u32(t214, t208);
															let t216: R<1> = R([t215[0]]);
															let t217 = t211 - cat_w(t216, Z1);
															t207 = R(core::array::from_fn(|r| vbslq_u32(t208[0], t217[r], t207[r])));
														}
														if any(&t209) {
															let t218 = ix_on(t209, t0);
															let t219 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t218, 208);
															let t220 = t219 + splat64(12u64.wrapping_mul(4u64));
															let t221 = lda_u32(t220, t209);
															let t222: R<1> = R([vceqq_u32(t221[0], t41[0])]);
															let mut t223 = Z2;
															let t224: R<1> = R([vandq_u32(t209[0], t222[0])]);
															let t225: R<1> = R([vbicq_u32(t209[0], t222[0])]);
															{
																let t226 = splat64(0u64);
																t223 = R(core::array::from_fn(|r| vbslq_u32(t224[0], t226[r], t223[r])));
															}
															if any(&t225) {
																let t227 = ix_on(t225, t0);
																let t228 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t227, 208);
																let t229 = t228 + splat64(14u64.wrapping_mul(4u64));
																let t230 = lda_u32(t229, t225);
																let t231 = x2 + splat64(16u64);
																let t232: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																let t233 = ldj_u64(|j| (t232[j] as *const u8) as *const u8);
																let t234 = shr64(t233, 32u64 as u32);
																let t235: R<1> = R([t234[0]]);
																let t236: R<1> = R([vceqq_u32(t230[0], t235[0])]);
																let mut t237 = Z2;
																let t238: R<1> = R([vandq_u32(t225[0], t236[0])]);
																let t239: R<1> = R([vbicq_u32(t225[0], t236[0])]);
																if any(&t238) {
																	let t240 = ix_on(t238, t0);
																	let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t240, 208);
																	let t242 = ix_on(t238, t0);
																	let t243 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t242, 208);
																	let t244 = t243 + splat64(15u64.wrapping_mul(4u64));
																	let t245 = lda_u32(t244, t238);
																	let t246: R<1> = R([t245[0]]);
																	let t247 = t241 - cat_w(t246, Z1);
																	t237 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t247[r], t237[r])));
																}
																if any(&t239) {
																	let t248 = ix_on(t239, t0);
																	let t249 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t248, 208);
																	let t250 = t249 + splat64(14u64.wrapping_mul(4u64));
																	let t251 = lda_u32(t250, t239);
																	let t252: R<1> = R([vceqq_u32(t251[0], t41[0])]);
																	let mut t253 = Z2;
																	let t254: R<1> = R([vandq_u32(t239[0], t252[0])]);
																	let t255: R<1> = R([vbicq_u32(t239[0], t252[0])]);
																	{
																		let t256 = splat64(0u64);
																		t253 = R(core::array::from_fn(|r| vbslq_u32(t254[0], t256[r], t253[r])));
																	}
																	if any(&t255) {
																		let t257 = ix_on(t255, t0);
																		let t258 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t257, 208);
																		let t259 = t258 + splat64(16u64.wrapping_mul(4u64));
																		let t260 = lda_u32(t259, t255);
																		let t261 = x2 + splat64(16u64);
																		let t262: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																		let t263 = ldj_u64(|j| (t262[j] as *const u8) as *const u8);
																		let t264 = shr64(t263, 32u64 as u32);
																		let t265: R<1> = R([t264[0]]);
																		let t266: R<1> = R([vceqq_u32(t260[0], t265[0])]);
																		let mut t267 = Z2;
																		let t268: R<1> = R([vandq_u32(t255[0], t266[0])]);
																		let t269: R<1> = R([vbicq_u32(t255[0], t266[0])]);
																		if any(&t268) {
																			let t270 = ix_on(t268, t0);
																			let t271 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t270, 208);
																			let t272 = ix_on(t268, t0);
																			let t273 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t272, 208);
																			let t274 = t273 + splat64(17u64.wrapping_mul(4u64));
																			let t275 = lda_u32(t274, t268);
																			let t276: R<1> = R([t275[0]]);
																			let t277 = t271 - cat_w(t276, Z1);
																			t267 = R(core::array::from_fn(|r| vbslq_u32(t268[0], t277[r], t267[r])));
																		}
																		if any(&t269) {
																			let t278 = ix_on(t269, t0);
																			let t279 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t278, 208);
																			let t280 = t279 + splat64(16u64.wrapping_mul(4u64));
																			let t281 = lda_u32(t280, t269);
																			let t282: R<1> = R([vceqq_u32(t281[0], t41[0])]);
																			let mut t283 = Z2;
																			let t284: R<1> = R([vandq_u32(t269[0], t282[0])]);
																			let t285: R<1> = R([vbicq_u32(t269[0], t282[0])]);
																			{
																				let t286 = splat64(0u64);
																				t283 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t286[r], t283[r])));
																			}
																			if any(&t285) {
																				let t287 = ix_on(t285, t0);
																				let t288 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t287, 208);
																				let t289 = t288 + splat64(18u64.wrapping_mul(4u64));
																				let t290 = lda_u32(t289, t285);
																				let t291 = x2 + splat64(16u64);
																				let t292: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																				let t293 = ldj_u64(|j| (t292[j] as *const u8) as *const u8);
																				let t294 = shr64(t293, 32u64 as u32);
																				let t295: R<1> = R([t294[0]]);
																				let t296: R<1> = R([vceqq_u32(t290[0], t295[0])]);
																				let mut t297 = Z2;
																				let t298: R<1> = R([vandq_u32(t285[0], t296[0])]);
																				let t299: R<1> = R([vbicq_u32(t285[0], t296[0])]);
																				if any(&t298) {
																					let t300 = ix_on(t298, t0);
																					let t301 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t300, 208);
																					let t302 = ix_on(t298, t0);
																					let t303 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t302, 208);
																					let t304 = t303 + splat64(19u64.wrapping_mul(4u64));
																					let t305 = lda_u32(t304, t298);
																					let t306: R<1> = R([t305[0]]);
																					let t307 = t301 - cat_w(t306, Z1);
																					t297 = R(core::array::from_fn(|r| vbslq_u32(t298[0], t307[r], t297[r])));
																				}
																				if any(&t299) {
																					let t308 = ix_on(t299, t0);
																					let t309 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t308, 208);
																					let t310 = t309 + splat64(18u64.wrapping_mul(4u64));
																					let t311 = lda_u32(t310, t299);
																					let t312: R<1> = R([vceqq_u32(t311[0], t41[0])]);
																					let mut t313 = Z2;
																					let t314: R<1> = R([vandq_u32(t299[0], t312[0])]);
																					let t315: R<1> = R([vbicq_u32(t299[0], t312[0])]);
																					{
																						let t316 = splat64(0u64);
																						t313 = R(core::array::from_fn(|r| vbslq_u32(t314[0], t316[r], t313[r])));
																					}
																					if any(&t315) {
																						let t317 = ix_on(t315, t0);
																						let t318 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t317, 208);
																						let t319 = t318 + splat64(20u64.wrapping_mul(4u64));
																						let t320 = lda_u32(t319, t315);
																						let t321 = x2 + splat64(16u64);
																						let t322: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																						let t323 = ldj_u64(|j| (t322[j] as *const u8) as *const u8);
																						let t324 = shr64(t323, 32u64 as u32);
																						let t325: R<1> = R([t324[0]]);
																						let t326: R<1> = R([vceqq_u32(t320[0], t325[0])]);
																						let mut t327 = Z2;
																						let t328: R<1> = R([vandq_u32(t315[0], t326[0])]);
																						let t329: R<1> = R([vbicq_u32(t315[0], t326[0])]);
																						if any(&t328) {
																							let t330 = ix_on(t328, t0);
																							let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t330, 208);
																							let t332 = ix_on(t328, t0);
																							let t333 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t332, 208);
																							let t334 = t333 + splat64(21u64.wrapping_mul(4u64));
																							let t335 = lda_u32(t334, t328);
																							let t336: R<1> = R([t335[0]]);
																							let t337 = t331 - cat_w(t336, Z1);
																							t327 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t337[r], t327[r])));
																						}
																						if any(&t329) {
																							let t338 = ix_on(t329, t0);
																							let t339 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t338, 208);
																							let t340 = t339 + splat64(20u64.wrapping_mul(4u64));
																							let t341 = lda_u32(t340, t329);
																							let t342: R<1> = R([vceqq_u32(t341[0], t41[0])]);
																							let mut t343 = Z2;
																							let t344: R<1> = R([vandq_u32(t329[0], t342[0])]);
																							let t345: R<1> = R([vbicq_u32(t329[0], t342[0])]);
																							{
																								let t346 = splat64(0u64);
																								t343 = R(core::array::from_fn(|r| vbslq_u32(t344[0], t346[r], t343[r])));
																							}
																							if any(&t345) {
																								let t347 = ix_on(t345, t0);
																								let t348 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t347, 208);
																								let t349 = t348 + splat64(22u64.wrapping_mul(4u64));
																								let t350 = lda_u32(t349, t345);
																								let t351 = x2 + splat64(16u64);
																								let t352: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																								let t353 = ldj_u64(|j| (t352[j] as *const u8) as *const u8);
																								let t354 = shr64(t353, 32u64 as u32);
																								let t355: R<1> = R([t354[0]]);
																								let t356: R<1> = R([vceqq_u32(t350[0], t355[0])]);
																								let mut t357 = Z2;
																								let t358: R<1> = R([vandq_u32(t345[0], t356[0])]);
																								let t359: R<1> = R([vbicq_u32(t345[0], t356[0])]);
																								if any(&t358) {
																									let t360 = ix_on(t358, t0);
																									let t361 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t360, 208);
																									let t362 = ix_on(t358, t0);
																									let t363 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t362, 208);
																									let t364 = t363 + splat64(23u64.wrapping_mul(4u64));
																									let t365 = lda_u32(t364, t358);
																									let t366: R<1> = R([t365[0]]);
																									let t367 = t361 - cat_w(t366, Z1);
																									t357 = R(core::array::from_fn(|r| vbslq_u32(t358[0], t367[r], t357[r])));
																								}
																								if any(&t359) {
																									let t368 = ix_on(t359, t0);
																									let t369 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t368, 208);
																									let t370 = t369 + splat64(22u64.wrapping_mul(4u64));
																									let t371 = lda_u32(t370, t359);
																									let t372: R<1> = R([vceqq_u32(t371[0], t41[0])]);
																									let mut t373 = Z2;
																									let t374: R<1> = R([vandq_u32(t359[0], t372[0])]);
																									let t375: R<1> = R([vbicq_u32(t359[0], t372[0])]);
																									{
																										let t376 = splat64(0u64);
																										t373 = R(core::array::from_fn(|r| vbslq_u32(t374[0], t376[r], t373[r])));
																									}
																									if any(&t375) {
																										let t377 = ix_on(t375, t0);
																										let t378 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t377, 208);
																										let t379 = t378 + splat64(24u64.wrapping_mul(4u64));
																										let t380 = lda_u32(t379, t375);
																										let t381 = x2 + splat64(16u64);
																										let t382: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																										let t383 = ldj_u64(|j| (t382[j] as *const u8) as *const u8);
																										let t384 = shr64(t383, 32u64 as u32);
																										let t385: R<1> = R([t384[0]]);
																										let t386: R<1> = R([vceqq_u32(t380[0], t385[0])]);
																										let mut t387 = Z2;
																										let t388: R<1> = R([vandq_u32(t375[0], t386[0])]);
																										let t389: R<1> = R([vbicq_u32(t375[0], t386[0])]);
																										if any(&t388) {
																											let t390 = ix_on(t388, t0);
																											let t391 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t390, 208);
																											let t392 = ix_on(t388, t0);
																											let t393 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t392, 208);
																											let t394 = t393 + splat64(25u64.wrapping_mul(4u64));
																											let t395 = lda_u32(t394, t388);
																											let t396: R<1> = R([t395[0]]);
																											let t397 = t391 - cat_w(t396, Z1);
																											t387 = R(core::array::from_fn(|r| vbslq_u32(t388[0], t397[r], t387[r])));
																										}
																										if any(&t389) {
																											let t398 = ix_on(t389, t0);
																											let t399 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t398, 208);
																											let t400 = t399 + splat64(24u64.wrapping_mul(4u64));
																											let t401 = lda_u32(t400, t389);
																											let t402: R<1> = R([vceqq_u32(t401[0], t41[0])]);
																											let mut t403 = Z2;
																											let t404: R<1> = R([vandq_u32(t389[0], t402[0])]);
																											let t405: R<1> = R([vbicq_u32(t389[0], t402[0])]);
																											{
																												let t406 = splat64(0u64);
																												t403 = R(core::array::from_fn(|r| vbslq_u32(t404[0], t406[r], t403[r])));
																											}
																											if any(&t405) {
																												let t407 = ix_on(t405, t0);
																												let t408 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t407, 208);
																												let t409 = t408 + splat64(26u64.wrapping_mul(4u64));
																												let t410 = lda_u32(t409, t405);
																												let t411 = x2 + splat64(16u64);
																												let t412: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																												let t413 = ldj_u64(|j| (t412[j] as *const u8) as *const u8);
																												let t414 = shr64(t413, 32u64 as u32);
																												let t415: R<1> = R([t414[0]]);
																												let t416: R<1> = R([vceqq_u32(t410[0], t415[0])]);
																												let mut t417 = Z2;
																												let t418: R<1> = R([vandq_u32(t405[0], t416[0])]);
																												let t419: R<1> = R([vbicq_u32(t405[0], t416[0])]);
																												if any(&t418) {
																													let t420 = ix_on(t418, t0);
																													let t421 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t420, 208);
																													let t422 = ix_on(t418, t0);
																													let t423 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t422, 208);
																													let t424 = t423 + splat64(27u64.wrapping_mul(4u64));
																													let t425 = lda_u32(t424, t418);
																													let t426: R<1> = R([t425[0]]);
																													let t427 = t421 - cat_w(t426, Z1);
																													t417 = R(core::array::from_fn(|r| vbslq_u32(t418[0], t427[r], t417[r])));
																												}
																												if any(&t419) {
																													let t428 = ix_on(t419, t0);
																													let t429 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t428, 208);
																													let t430 = t429 + splat64(26u64.wrapping_mul(4u64));
																													let t431 = lda_u32(t430, t419);
																													let t432: R<1> = R([vceqq_u32(t431[0], t41[0])]);
																													let mut t433 = Z2;
																													let t434: R<1> = R([vandq_u32(t419[0], t432[0])]);
																													let t435: R<1> = R([vbicq_u32(t419[0], t432[0])]);
																													{
																														let t436 = splat64(0u64);
																														t433 = R(core::array::from_fn(|r| vbslq_u32(t434[0], t436[r], t433[r])));
																													}
																													if any(&t435) {
																														let t437 = ix_on(t435, t0);
																														let t438 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t437, 208);
																														let t439 = t438 + splat64(28u64.wrapping_mul(4u64));
																														let t440 = lda_u32(t439, t435);
																														let t441 = x2 + splat64(16u64);
																														let t442: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																														let t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
																														let t444 = shr64(t443, 32u64 as u32);
																														let t445: R<1> = R([t444[0]]);
																														let t446: R<1> = R([vceqq_u32(t440[0], t445[0])]);
																														let mut t447 = Z2;
																														let t448: R<1> = R([vandq_u32(t435[0], t446[0])]);
																														let t449: R<1> = R([vbicq_u32(t435[0], t446[0])]);
																														if any(&t448) {
																															let t450 = ix_on(t448, t0);
																															let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t450, 208);
																															let t452 = ix_on(t448, t0);
																															let t453 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t452, 208);
																															let t454 = t453 + splat64(29u64.wrapping_mul(4u64));
																															let t455 = lda_u32(t454, t448);
																															let t456: R<1> = R([t455[0]]);
																															let t457 = t451 - cat_w(t456, Z1);
																															t447 = R(core::array::from_fn(|r| vbslq_u32(t448[0], t457[r], t447[r])));
																														}
																														if any(&t449) {
																															let t458 = ix_on(t449, t0);
																															let t459 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t458, 208);
																															let t460 = t459 + splat64(28u64.wrapping_mul(4u64));
																															let t461 = lda_u32(t460, t449);
																															let t462: R<1> = R([vceqq_u32(t461[0], t41[0])]);
																															let mut t463 = Z2;
																															let t464: R<1> = R([vandq_u32(t449[0], t462[0])]);
																															let t465: R<1> = R([vbicq_u32(t449[0], t462[0])]);
																															{
																																let t466 = splat64(0u64);
																																t463 = R(core::array::from_fn(|r| vbslq_u32(t464[0], t466[r], t463[r])));
																															}
																															if any(&t465) {
																																let t467 = ix_on(t465, t0);
																																let t468 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t467, 208);
																																let t469 = t468 + splat64(30u64.wrapping_mul(4u64));
																																let t470 = lda_u32(t469, t465);
																																let t471 = x2 + splat64(16u64);
																																let t472: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																let t473 = ldj_u64(|j| (t472[j] as *const u8) as *const u8);
																																let t474 = shr64(t473, 32u64 as u32);
																																let t475: R<1> = R([t474[0]]);
																																let t476: R<1> = R([vceqq_u32(t470[0], t475[0])]);
																																let mut t477 = Z2;
																																let t478: R<1> = R([vandq_u32(t465[0], t476[0])]);
																																let t479: R<1> = R([vbicq_u32(t465[0], t476[0])]);
																																if any(&t478) {
																																	let t480 = ix_on(t478, t0);
																																	let t481 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t480, 208);
																																	let t482 = ix_on(t478, t0);
																																	let t483 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t482, 208);
																																	let t484 = t483 + splat64(31u64.wrapping_mul(4u64));
																																	let t485 = lda_u32(t484, t478);
																																	let t486: R<1> = R([t485[0]]);
																																	let t487 = t481 - cat_w(t486, Z1);
																																	t477 = R(core::array::from_fn(|r| vbslq_u32(t478[0], t487[r], t477[r])));
																																}
																																if any(&t479) {
																																	let t488 = ix_on(t479, t0);
																																	let t489 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t488, 208);
																																	let t490 = t489 + splat64(30u64.wrapping_mul(4u64));
																																	let t491 = lda_u32(t490, t479);
																																	let t492: R<1> = R([vceqq_u32(t491[0], t41[0])]);
																																	let mut t493 = Z2;
																																	let t494: R<1> = R([vandq_u32(t479[0], t492[0])]);
																																	let t495: R<1> = R([vbicq_u32(t479[0], t492[0])]);
																																	{
																																		let t496 = splat64(0u64);
																																		t493 = R(core::array::from_fn(|r| vbslq_u32(t494[0], t496[r], t493[r])));
																																	}
																																	if any(&t495) {
																																		let t497 = ix_on(t495, t0);
																																		let t498 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t497, 208);
																																		let t499 = t498 + splat64(32u64.wrapping_mul(4u64));
																																		let t500 = lda_u32(t499, t495);
																																		let t501 = x2 + splat64(16u64);
																																		let t502: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																		let t503 = ldj_u64(|j| (t502[j] as *const u8) as *const u8);
																																		let t504 = shr64(t503, 32u64 as u32);
																																		let t505: R<1> = R([t504[0]]);
																																		let t506: R<1> = R([vceqq_u32(t500[0], t505[0])]);
																																		let mut t507 = Z2;
																																		let t508: R<1> = R([vandq_u32(t495[0], t506[0])]);
																																		let t509: R<1> = R([vbicq_u32(t495[0], t506[0])]);
																																		if any(&t508) {
																																			let t510 = ix_on(t508, t0);
																																			let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t510, 208);
																																			let t512 = ix_on(t508, t0);
																																			let t513 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t512, 208);
																																			let t514 = t513 + splat64(33u64.wrapping_mul(4u64));
																																			let t515 = lda_u32(t514, t508);
																																			let t516: R<1> = R([t515[0]]);
																																			let t517 = t511 - cat_w(t516, Z1);
																																			t507 = R(core::array::from_fn(|r| vbslq_u32(t508[0], t517[r], t507[r])));
																																		}
																																		if any(&t509) {
																																			let t518 = ix_on(t509, t0);
																																			let t519 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t518, 208);
																																			let t520 = t519 + splat64(32u64.wrapping_mul(4u64));
																																			let t521 = lda_u32(t520, t509);
																																			let t522: R<1> = R([vceqq_u32(t521[0], t41[0])]);
																																			let mut t523 = Z2;
																																			let t524: R<1> = R([vandq_u32(t509[0], t522[0])]);
																																			let t525: R<1> = R([vbicq_u32(t509[0], t522[0])]);
																																			{
																																				let t526 = splat64(0u64);
																																				t523 = R(core::array::from_fn(|r| vbslq_u32(t524[0], t526[r], t523[r])));
																																			}
																																			if any(&t525) {
																																				let t527 = ix_on(t525, t0);
																																				let t528 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t527, 208);
																																				let t529 = t528 + splat64(34u64.wrapping_mul(4u64));
																																				let t530 = lda_u32(t529, t525);
																																				let t531 = x2 + splat64(16u64);
																																				let t532: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																				let t533 = ldj_u64(|j| (t532[j] as *const u8) as *const u8);
																																				let t534 = shr64(t533, 32u64 as u32);
																																				let t535: R<1> = R([t534[0]]);
																																				let t536: R<1> = R([vceqq_u32(t530[0], t535[0])]);
																																				let mut t537 = Z2;
																																				let t538: R<1> = R([vandq_u32(t525[0], t536[0])]);
																																				let t539: R<1> = R([vbicq_u32(t525[0], t536[0])]);
																																				if any(&t538) {
																																					let t540 = ix_on(t538, t0);
																																					let t541 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t540, 208);
																																					let t542 = ix_on(t538, t0);
																																					let t543 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t542, 208);
																																					let t544 = t543 + splat64(35u64.wrapping_mul(4u64));
																																					let t545 = lda_u32(t544, t538);
																																					let t546: R<1> = R([t545[0]]);
																																					let t547 = t541 - cat_w(t546, Z1);
																																					t537 = R(core::array::from_fn(|r| vbslq_u32(t538[0], t547[r], t537[r])));
																																				}
																																				if any(&t539) {
																																					let t548 = ix_on(t539, t0);
																																					let t549 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t548, 208);
																																					let t550 = t549 + splat64(34u64.wrapping_mul(4u64));
																																					let t551 = lda_u32(t550, t539);
																																					let t552: R<1> = R([vceqq_u32(t551[0], t41[0])]);
																																					let mut t553 = Z2;
																																					let t554: R<1> = R([vandq_u32(t539[0], t552[0])]);
																																					let t555: R<1> = R([vbicq_u32(t539[0], t552[0])]);
																																					{
																																						let t556 = splat64(0u64);
																																						t553 = R(core::array::from_fn(|r| vbslq_u32(t554[0], t556[r], t553[r])));
																																					}
																																					if any(&t555) {
																																						let t557 = ix_on(t555, t0);
																																						let t558 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t557, 208);
																																						let t559 = t558 + splat64(36u64.wrapping_mul(4u64));
																																						let t560 = lda_u32(t559, t555);
																																						let t561 = x2 + splat64(16u64);
																																						let t562: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																						let t563 = ldj_u64(|j| (t562[j] as *const u8) as *const u8);
																																						let t564 = shr64(t563, 32u64 as u32);
																																						let t565: R<1> = R([t564[0]]);
																																						let t566: R<1> = R([vceqq_u32(t560[0], t565[0])]);
																																						let mut t567 = Z2;
																																						let t568: R<1> = R([vandq_u32(t555[0], t566[0])]);
																																						let t569: R<1> = R([vbicq_u32(t555[0], t566[0])]);
																																						if any(&t568) {
																																							let t570 = ix_on(t568, t0);
																																							let t571 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t570, 208);
																																							let t572 = ix_on(t568, t0);
																																							let t573 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t572, 208);
																																							let t574 = t573 + splat64(37u64.wrapping_mul(4u64));
																																							let t575 = lda_u32(t574, t568);
																																							let t576: R<1> = R([t575[0]]);
																																							let t577 = t571 - cat_w(t576, Z1);
																																							t567 = R(core::array::from_fn(|r| vbslq_u32(t568[0], t577[r], t567[r])));
																																						}
																																						if any(&t569) {
																																							let t578 = ix_on(t569, t0);
																																							let t579 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t578, 208);
																																							let t580 = t579 + splat64(36u64.wrapping_mul(4u64));
																																							let t581 = lda_u32(t580, t569);
																																							let t582: R<1> = R([vceqq_u32(t581[0], t41[0])]);
																																							let mut t583 = Z2;
																																							let t584: R<1> = R([vandq_u32(t569[0], t582[0])]);
																																							let t585: R<1> = R([vbicq_u32(t569[0], t582[0])]);
																																							{
																																								let t586 = splat64(0u64);
																																								t583 = R(core::array::from_fn(|r| vbslq_u32(t584[0], t586[r], t583[r])));
																																							}
																																							if any(&t585) {
																																								let t587 = ix_on(t585, t0);
																																								let t588 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t587, 208);
																																								let t589 = t588 + splat64(38u64.wrapping_mul(4u64));
																																								let t590 = lda_u32(t589, t585);
																																								let t591 = x2 + splat64(16u64);
																																								let t592: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																								let t593 = ldj_u64(|j| (t592[j] as *const u8) as *const u8);
																																								let t594 = shr64(t593, 32u64 as u32);
																																								let t595: R<1> = R([t594[0]]);
																																								let t596: R<1> = R([vceqq_u32(t590[0], t595[0])]);
																																								let mut t597 = Z2;
																																								let t598: R<1> = R([vandq_u32(t585[0], t596[0])]);
																																								let t599: R<1> = R([vbicq_u32(t585[0], t596[0])]);
																																								if any(&t598) {
																																									let t600 = ix_on(t598, t0);
																																									let t601 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t600, 208);
																																									let t602 = ix_on(t598, t0);
																																									let t603 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t602, 208);
																																									let t604 = t603 + splat64(39u64.wrapping_mul(4u64));
																																									let t605 = lda_u32(t604, t598);
																																									let t606: R<1> = R([t605[0]]);
																																									let t607 = t601 - cat_w(t606, Z1);
																																									t597 = R(core::array::from_fn(|r| vbslq_u32(t598[0], t607[r], t597[r])));
																																								}
																																								if any(&t599) {
																																									let t608 = ix_on(t599, t0);
																																									let t609 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t608, 208);
																																									let t610 = t609 + splat64(38u64.wrapping_mul(4u64));
																																									let t611 = lda_u32(t610, t599);
																																									let t612: R<1> = R([vceqq_u32(t611[0], t41[0])]);
																																									let mut t613 = Z2;
																																									let t614: R<1> = R([vandq_u32(t599[0], t612[0])]);
																																									let t615: R<1> = R([vbicq_u32(t599[0], t612[0])]);
																																									{
																																										let t616 = splat64(0u64);
																																										t613 = R(core::array::from_fn(|r| vbslq_u32(t614[0], t616[r], t613[r])));
																																									}
																																									{
																																										let t617 = splat64(0u64);
																																										t613 = R(core::array::from_fn(|r| vbslq_u32(t615[0], t617[r], t613[r])));
																																									}
																																									t597 = R(core::array::from_fn(|r| vbslq_u32(t599[0], t613[r], t597[r])));
																																								}
																																								t583 = R(core::array::from_fn(|r| vbslq_u32(t585[0], t597[r], t583[r])));
																																							}
																																							t567 = R(core::array::from_fn(|r| vbslq_u32(t569[0], t583[r], t567[r])));
																																						}
																																						t553 = R(core::array::from_fn(|r| vbslq_u32(t555[0], t567[r], t553[r])));
																																					}
																																					t537 = R(core::array::from_fn(|r| vbslq_u32(t539[0], t553[r], t537[r])));
																																				}
																																				t523 = R(core::array::from_fn(|r| vbslq_u32(t525[0], t537[r], t523[r])));
																																			}
																																			t507 = R(core::array::from_fn(|r| vbslq_u32(t509[0], t523[r], t507[r])));
																																		}
																																		t493 = R(core::array::from_fn(|r| vbslq_u32(t495[0], t507[r], t493[r])));
																																	}
																																	t477 = R(core::array::from_fn(|r| vbslq_u32(t479[0], t493[r], t477[r])));
																																}
																																t463 = R(core::array::from_fn(|r| vbslq_u32(t465[0], t477[r], t463[r])));
																															}
																															t447 = R(core::array::from_fn(|r| vbslq_u32(t449[0], t463[r], t447[r])));
																														}
																														t433 = R(core::array::from_fn(|r| vbslq_u32(t435[0], t447[r], t433[r])));
																													}
																													t417 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t433[r], t417[r])));
																												}
																												t403 = R(core::array::from_fn(|r| vbslq_u32(t405[0], t417[r], t403[r])));
																											}
																											t387 = R(core::array::from_fn(|r| vbslq_u32(t389[0], t403[r], t387[r])));
																										}
																										t373 = R(core::array::from_fn(|r| vbslq_u32(t375[0], t387[r], t373[r])));
																									}
																									t357 = R(core::array::from_fn(|r| vbslq_u32(t359[0], t373[r], t357[r])));
																								}
																								t343 = R(core::array::from_fn(|r| vbslq_u32(t345[0], t357[r], t343[r])));
																							}
																							t327 = R(core::array::from_fn(|r| vbslq_u32(t329[0], t343[r], t327[r])));
																						}
																						t313 = R(core::array::from_fn(|r| vbslq_u32(t315[0], t327[r], t313[r])));
																					}
																					t297 = R(core::array::from_fn(|r| vbslq_u32(t299[0], t313[r], t297[r])));
																				}
																				t283 = R(core::array::from_fn(|r| vbslq_u32(t285[0], t297[r], t283[r])));
																			}
																			t267 = R(core::array::from_fn(|r| vbslq_u32(t269[0], t283[r], t267[r])));
																		}
																		t253 = R(core::array::from_fn(|r| vbslq_u32(t255[0], t267[r], t253[r])));
																	}
																	t237 = R(core::array::from_fn(|r| vbslq_u32(t239[0], t253[r], t237[r])));
																}
																t223 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t237[r], t223[r])));
															}
															t207 = R(core::array::from_fn(|r| vbslq_u32(t209[0], t223[r], t207[r])));
														}
														t193 = R(core::array::from_fn(|r| vbslq_u32(t195[0], t207[r], t193[r])));
													}
													t177 = R(core::array::from_fn(|r| vbslq_u32(t179[0], t193[r], t177[r])));
												}
												t163 = R(core::array::from_fn(|r| vbslq_u32(t165[0], t177[r], t163[r])));
											}
											t147 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t163[r], t147[r])));
										}
										t133 = R(core::array::from_fn(|r| vbslq_u32(t135[0], t147[r], t133[r])));
									}
									t117 = R(core::array::from_fn(|r| vbslq_u32(t119[0], t133[r], t117[r])));
								}
								t103 = R(core::array::from_fn(|r| vbslq_u32(t105[0], t117[r], t103[r])));
							}
							t87 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t103[r], t87[r])));
						}
						t73 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t87[r], t73[r])));
					}
					t57 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t73[r], t57[r])));
				}
				t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t57[r], t43[r])));
			}
			t26 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t43[r], t26[r])));
		}
		let t618 = x2 + splat64(16u64);
		let t619: [usize; 16] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t620 = ldj_u64(|j| (t619[j] as *const u8) as *const u8);
		let t621: R<1> = R([t620[0]]);
		let t622: R<1> = R([t621[0]]);
		let t623 = t26 + cat_w(t622, Z1);
		let t624 = t623 + splat64(320u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t624[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia445782d9476d145(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: *const u8 = core::ptr::null();
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: bool = false;
	let mut x56: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x57, mut x58, mut x61, mut x62, mut x63, mut x64, mut x67, mut x70, mut x71, mut x72, mut x65_0, mut x66_0, mut x65_4, mut x66_4] = [Z1; 17];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x37.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x42 = 0u32;
		't16: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t17 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x43);
		x45 = i6874341529fc457a(l, lid0, splat(u32::MAX), x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t18 = iota(x49);
			let t19 = splat(x44);
			let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
			let mut t21: R<1> = t20;
			if any(&t20) {
				let t22: R<2>;
				let t23 = bits(&t20);
				if t23.count_ones() <= 2 {
					let mut t24 = [0u32; 32];
					let mut t25 = t23;
					while t25 != 0 {
						let j = t25.trailing_zeros() as usize;
						t25 &= t25 - 1;
						let t26 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t27: u64 = t26 as u64;
						t24[j] = t27 as u32;
						t24[16 + j] = (t27 >> 32) as u32;
					}
					t22 = core::mem::transmute::<[u32; 32], R<2>>(t24);
				} else {
					t22 = iad27f547e8f12d89(l, lid0, t20, x43, t18);
				}
				let t28: R<1> = R([t22[0]]);
				let t29: R<1>;
				let t30 = bits(&t20);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t31[j]);
						t32[j] = t34;
					}
					t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
				} else {
					t29 = ie753be31fd6aa15a(l, lid0, t20, x38, t28);
				}
				let t35 = splat(4294967295u32);
				let t36: R<1> = R([vceqq_u32(t29[0], t35[0])]);
				t21 = R([vbslq_u32(t20[0], t36[0], t21[0])]);
			}
			x50 = t21;
			let mut t37 = Z1;
			let t38: R<1> = R([vmvnq_u32(x50[0])]);
			{
				let t39 = splat(1u32);
				t37 = R([vbslq_u32(x50[0], t39[0], t37[0])]);
			}
			{
				let t40 = Z1;
				t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
			}
			let t41 = i7c10261a91c95018(l, lid0, splat(u32::MAX), t37, x30, x31, shared);
			x47 = x47.wrapping_add(t41);
			x48 = x48.wrapping_add(x31);
		}
		let t42 = splat(x47);
		x47 = i6b52d316c7b8e66f(l, lid0, splat(u32::MAX), t42, x30, shared);
		let t43 = Z1;
		x51 = t43;
		if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		} else {
			let t44 = iota(x30);
			let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			{
				let t47: R<1>;
				let t48 = bits(&t46);
				let mut t49 = [0u32; 16];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = if4a789fdf7d52a3e(l, lid0, x38, x47);
					t49[j] = t51;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t49);
				x51 = R([vbslq_u32(t46[0], t47[0], x51[0])]);
			}
		}
		x52 = i6b52d316c7b8e66f(l, lid0, splat(u32::MAX), x51, x30, shared);
		x53 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x38, x47);
		let t52 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x38);
		let t53: u32;
		if ((x53) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t53 = 0u32;
		}
		x54 = t53;
		let t54: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i9aee94724eddf553(l, lid0, splat(u32::MAX), arg5, 12u32, t54);
		let t55: u32;
		if x55 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i546f9f6ad91caeb2(l, lid0, splat(u32::MAX), t56, x30, x31, shared);
		let t58 = splat(t57);
		let t59 = i6b52d316c7b8e66f(l, lid0, splat(u32::MAX), t58, x30, shared);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			i349f9384c1fb7243(l, lid0, splat(u32::MAX), x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t43;
		x58 = t43;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t43;
			let t60 = splat(4294967295u32);
			x62 = t60;
			x63 = t43;
			if (((x60) as u64 + 15) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 15) < ((x44) as u64) {
				let t61 = iota(x60);
				let t62 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x43, t61);
				x61 = R([t62[0]]);
				x62 = ie753be31fd6aa15a(l, lid0, splat(u32::MAX), x38, x61);
				let t63: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
					let t64 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t63 = R(core::array::from_fn(|r| vld1q_u32((t64 as *const u32).add(16 * r))));
				} else {
					let mut t65 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
						let t66 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t67 = (4u32 as usize) * 1;
						t65 = ldj_u32(|j| t66.add(j * t67) as *const u8);
					} else {
						let t68: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t65 = ld_u32(x37 as *const u8, t68, 1);
					}
					t63 = t65;
				}
				x63 = t63;
			} else {
				let t69 = iota(x60);
				let t70 = splat(x44);
				let t71: R<1> = R([vcltq_u32(t69[0], t70[0])]);
				let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
				if any(&t72) {
					let t73: R<2>;
					let t74 = bits(&t72);
					if t74.count_ones() <= 2 {
						let mut t75 = [0u32; 32];
						let mut t76 = t74;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[16 + j] = (t78 >> 32) as u32;
						}
						t73 = core::mem::transmute::<[u32; 32], R<2>>(t75);
					} else {
						t73 = iad27f547e8f12d89(l, lid0, t72, x43, t69);
					}
					let t79: R<1> = R([t73[0]]);
					x61 = R([vbslq_u32(t72[0], t79[0], x61[0])]);
					let t80: R<1>;
					let t81 = bits(&t72);
					if t81.count_ones() <= 2 {
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
						let mut t83 = [0u32; 16];
						let mut t84 = t81;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t82[j]);
							t83[j] = t85;
						}
						t80 = core::mem::transmute::<[u32; 16], R<1>>(t83);
					} else {
						t80 = ie753be31fd6aa15a(l, lid0, t72, x38, x61);
					}
					x62 = R([vbslq_u32(t72[0], t80[0], x62[0])]);
					let t86: R<1>;
					if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
						let t87 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t86 = R(core::array::from_fn(|r| vld1q_u32((t87 as *const u32).add(16 * r))));
					} else {
						let mut t88 = Z1;
						if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
							let t89 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t90 = (4u32 as usize) * 1;
							t88 = ldj_u32(|j| t89.add(j * t90) as *const u8);
						} else {
							let t91: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t92 = ix_on(t72, t91);
							t88 = ld_u32(x37 as *const u8, t92, 1);
						}
						t86 = t88;
					}
					x63 = R([vbslq_u32(t72[0], t86[0], x63[0])]);
				}
			}
			let t93: R<1> = R([vceqq_u32(x62[0], t60[0])]);
			let t94 = iota(x60);
			let t95 = splat(x44);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			x64 = R([vandq_u32(t96[0], t93[0])]);
			let mut t97 = Z1;
			let t98: R<1> = R([vmvnq_u32(x64[0])]);
			{
				let t99 = splat(1u32);
				t97 = R([vbslq_u32(x64[0], t99[0], t97[0])]);
			}
			{
				t97 = R([vbslq_u32(t98[0], t43[0], t97[0])]);
			}
			let t100 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t97, x30, x31, shared);
			let t101 = iota(0u32);
			x65_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 8);
			x65_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t102 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x63, x30, x31, shared);
			x66_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t101, 8);
			x66_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t103 = splat(x52);
			let t104: R<1> = R([vcltq_u32(x58[0], t103[0])]);
			let mut t105 = Z1;
			let t106: R<1> = R([vmvnq_u32(t104[0])]);
			{
				let t107 = splat(x52);
				let t108: R<1> = R([vsubq_u32(t107[0], x58[0])]);
				let t109: R<1> = R([vcltq_u32(t108[0], x65_4[0])]);
				let mut t110 = Z1;
				let t111: R<1> = R([vandq_u32(t104[0], t109[0])]);
				let t112: R<1> = R([vbicq_u32(t104[0], t109[0])]);
				{
					let t113 = splat(x52);
					let t114: R<1> = R([vsubq_u32(t113[0], x58[0])]);
					t110 = R([vbslq_u32(t111[0], t114[0], t110[0])]);
				}
				{
					t110 = R([vbslq_u32(t112[0], x65_4[0], t110[0])]);
				}
				t105 = R([vbslq_u32(t104[0], t110[0], t105[0])]);
			}
			{
				t105 = R([vbslq_u32(t106[0], t43[0], t105[0])]);
			}
			x67 = t105;
			if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
			} else {
				let t115 = iota(x30);
				let t116: R<1> = R([vceqq_u32(t115[0], t43[0])]);
				let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
				{
					x68 = 0u32;
					let mut t118 = t117;
					loop {
						let t119 = splat(x68);
						let t120: R<1> = R([vcltq_u32(t119[0], x67[0])]);
						t118 = R([vandq_u32(t118[0], t120[0])]);
						if !any(&t118) { break; }
						x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t118) { (shared_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
						if any(&t118) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t121: R<1> = R([vandq_u32(t118[0], live[0])]);
						let t122 = x68;
						x68 = x68.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x60) as u64 + 15) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 15) < ((x44) as u64) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t123: R<1> = R([vcneq_u32(x62[0], t60[0])]);
				let mut t124 = Z1;
				let t125: R<1> = R([vmvnq_u32(t123[0])]);
				{
					t124 = R([vbslq_u32(t123[0], x62[0], t124[0])]);
				}
				if any(&t125) {
					let t126 = splat(x52);
					let t127: R<1> = R([vcltq_u32(x70[0], t126[0])]);
					let mut t128 = Z1;
					let t129: R<1> = R([vandq_u32(t125[0], t127[0])]);
					let t130: R<1> = R([vbicq_u32(t125[0], t127[0])]);
					if any(&t129) {
						let t131 = splat(1u32);
						let t132: R<1> = R([vaddq_u32(t131[0], x65_0[0])]);
						let t133 = ix_on(t129, t132);
						let t134 = shared_x28 as *const u32;
						let mut t135 = Z1;
						let t136 = words1(t133);
						t135 = ldj_u32(|j| t134.add(t136[j] as usize) as *const u8);
						t128 = R([vbslq_u32(t129[0], t135[0], t128[0])]);
					}
					{
						let t137 = splat(x52);
						let t138: R<1> = R([vsubq_u32(x70[0], t137[0])]);
						let t139 = splat(x46);
						let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
						let t141 = splat(x56);
						let t142: R<1> = R([vaddq_u32(t141[0], t140[0])]);
						t128 = R([vbslq_u32(t130[0], t142[0], t128[0])]);
					}
					t124 = R([vbslq_u32(t125[0], t128[0], t124[0])]);
				}
				x71 = t124;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t143 = splat(4u32);
				let t144: R<1> = R([vaddq_u32(x71[0], t143[0])]);
				let t145 = words1(t144);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t145[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t146 = splat(0u16 as u32);
					let t147 = words1(x71);
					stjf_u16(t146, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t147[j] as usize * 1));
					let t148 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t149 = splat(24u32);
				let t150: R<1> = R([vaddq_u32(x71[0], t149[0])]);
				let t151 = splat(8u32);
				let t152 = words1(t150);
				stjf_u32(t151, |j| (x38 as *mut u8).add(t152[j] as usize * 1));
				let t153 = splat(28u32);
				let t154: R<1> = R([vaddq_u32(x71[0], t153[0])]);
				let t155 = words1(t154);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t155[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t156: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t157 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x37, x44, x45, t156, x74);
					let t158 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x37, x44, x45, x72, x74);
					let t159: R<1> = R([vsubq_u32(t157[0], t158[0])]);
					let t160 = splat(32u32);
					let t161: R<1> = R([vaddq_u32(x71[0], t160[0])]);
					let t162 = splat(4u32.wrapping_mul(x74));
					let t163: R<1> = R([vaddq_u32(t161[0], t162[0])]);
					let t164 = words1(t163);
					stjf_u32(t159, |j| (x38 as *mut u8).add(t164[j] as usize * 1));
					let t165 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t166 = words1(x71);
				stjf_u32(x61, |j| (x38 as *mut u8).add(t166[j] as usize * 1));
				if any(&x64) {
					i21ebaf69a2308f27(l, lid0, x64, x38, x71);
				}
			} else {
				let t167 = splat(x44);
				let t168: R<1> = R([vcltq_u32(t94[0], t167[0])]);
				let t169: R<1> = R([vandq_u32(live[0], t168[0])]);
				if any(&t169) {
					x70 = R([vaddq_u32(x58[0], x65_0[0])]);
					let t170: R<1> = R([vcneq_u32(x62[0], t60[0])]);
					let mut t171 = Z1;
					let t172: R<1> = R([vandq_u32(t169[0], t170[0])]);
					let t173: R<1> = R([vbicq_u32(t169[0], t170[0])]);
					{
						t171 = R([vbslq_u32(t172[0], x62[0], t171[0])]);
					}
					if any(&t173) {
						let t174 = splat(x52);
						let t175: R<1> = R([vcltq_u32(x70[0], t174[0])]);
						let mut t176 = Z1;
						let t177: R<1> = R([vandq_u32(t173[0], t175[0])]);
						let t178: R<1> = R([vbicq_u32(t173[0], t175[0])]);
						if any(&t177) {
							let t179 = splat(1u32);
							let t180: R<1> = R([vaddq_u32(t179[0], x65_0[0])]);
							let t181 = ix_on(t177, t180);
							let t182 = shared_x28 as *const u32;
							let mut t183 = Z1;
							let t184 = words1(t181);
							t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
							t176 = R([vbslq_u32(t177[0], t183[0], t176[0])]);
						}
						{
							let t185 = splat(x52);
							let t186: R<1> = R([vsubq_u32(x70[0], t185[0])]);
							let t187 = splat(x46);
							let t188: R<1> = R([vmulq_u32(t186[0], t187[0])]);
							let t189 = splat(x56);
							let t190: R<1> = R([vaddq_u32(t189[0], t188[0])]);
							t176 = R([vbslq_u32(t178[0], t190[0], t176[0])]);
						}
						t171 = R([vbslq_u32(t173[0], t176[0], t171[0])]);
					}
					x71 = t171;
					x72 = R([vaddq_u32(x57[0], x66_0[0])]);
					let t191 = splat(4u32);
					let t192: R<1> = R([vaddq_u32(x71[0], t191[0])]);
					let t193 = words1(t192);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t193[j] as usize * 1));
					x73 = 0u32;
					loop {
						if !(x73 < 4u32) { break; }
						let t194 = splat(0u16 as u32);
						let t195 = words1(x71);
						stj_u16(t169, t194, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t195[j] as usize * 1));
						let t196 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t197 = splat(24u32);
					let t198: R<1> = R([vaddq_u32(x71[0], t197[0])]);
					let t199 = splat(8u32);
					let t200 = words1(t198);
					stj_u32(t169, t199, |j| (x38 as *mut u8).add(t200[j] as usize * 1));
					let t201 = splat(28u32);
					let t202: R<1> = R([vaddq_u32(x71[0], t201[0])]);
					let t203 = words1(t202);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t203[j] as usize * 1));
					x74 = 0u32;
					loop {
						if !(x74 < 8u32) { break; }
						let t204: R<1> = R([vaddq_u32(x72[0], x63[0])]);
						let t205: R<1>;
						let t206 = bits(&t169);
						if t206.count_ones() <= 2 {
							let t207 = core::mem::transmute::<R<1>, [u32; 16]>(t204);
							let mut t208 = [0u32; 16];
							let mut t209 = t206;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t207[j], x74);
								t208[j] = t210;
							}
							t205 = core::mem::transmute::<[u32; 16], R<1>>(t208);
						} else {
							t205 = i62bb23e3987d8d8f(l, lid0, t169, x37, x44, x45, t204, x74);
						}
						let t211: R<1>;
						let t212 = bits(&t169);
						if t212.count_ones() <= 2 {
							let t213 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
							let mut t214 = [0u32; 16];
							let mut t215 = t212;
							while t215 != 0 {
								let j = t215.trailing_zeros() as usize;
								t215 &= t215 - 1;
								let t216 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t213[j], x74);
								t214[j] = t216;
							}
							t211 = core::mem::transmute::<[u32; 16], R<1>>(t214);
						} else {
							t211 = i62bb23e3987d8d8f(l, lid0, t169, x37, x44, x45, x72, x74);
						}
						let t217: R<1> = R([vsubq_u32(t205[0], t211[0])]);
						let t218 = splat(32u32);
						let t219: R<1> = R([vaddq_u32(x71[0], t218[0])]);
						let t220 = splat(4u32.wrapping_mul(x74));
						let t221: R<1> = R([vaddq_u32(t219[0], t220[0])]);
						let t222 = words1(t221);
						stj_u32(t169, t217, |j| (x38 as *mut u8).add(t222[j] as usize * 1));
						let t223 = x74;
						x74 = x74.wrapping_add(1u32);
					}
					let t224 = words1(x71);
					stj_u32(t169, x61, |j| (x38 as *mut u8).add(t224[j] as usize * 1));
					let t225: R<1> = R([vandq_u32(t169[0], x64[0])]);
					if any(&t225) {
						i21ebaf69a2308f27(l, lid0, t225, x38, x71);
					}
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x59 = x59.wrapping_add(x31);
		}
		if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		} else {
			let t226 = iota(x30);
			let t227: R<1> = R([vceqq_u32(t226[0], t43[0])]);
			let t228: R<1> = R([vandq_u32(live[0], t227[0])]);
			{
				if any(&t228) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
				if ((x47) > (x52)) {
					if any(&t228) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t229 = iota(x30);
		let t230 = Z1;
		let t231: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t232: R<1> = R([vandq_u32(live[0], t231[0])]);
		if any(&t232) {
			x40 = 0u32;
			let mut t233 = t232;
			loop {
				let t234: R<1>;
				let t235 = bits(&t233);
				let mut t236 = [0u32; 16];
				let mut t237 = t235;
				while t237 != 0 {
					let j = t237.trailing_zeros() as usize;
					t237 &= t237 - 1;
					let t238 = i2f8ba3661375c634(l, lid0, x39);
					t236[j] = t238;
				}
				t234 = core::mem::transmute::<[u32; 16], R<1>>(t236);
				let t239 = splat(x40);
				let t240: R<1> = R([vcltq_u32(t239[0], t234[0])]);
				t233 = R([vandq_u32(t233[0], t240[0])]);
				if !any(&t233) { break; }
				let mut t241 = Z1;
				let t242: R<2>;
				let t243 = bits(&t233);
				let mut t244 = [0u32; 32];
				let mut t245 = t243;
				while t245 != 0 {
					let j = t245.trailing_zeros() as usize;
					t245 &= t245 - 1;
					let t246 = ic7474d6b40a5db1b(l, lid0, x39, x40);
					let t247: u64 = t246 as u64;
					t244[j] = t247 as u32;
					t244[16 + j] = (t247 >> 32) as u32;
				}
				t242 = core::mem::transmute::<[u32; 32], R<2>>(t244);
				let t248: R<1> = R([t242[0]]);
				let t249: R<1>;
				let t250 = bits(&t233);
				let t251 = core::mem::transmute::<R<1>, [u32; 16]>(t248);
				let mut t252 = [0u32; 16];
				let mut t253 = t250;
				while t253 != 0 {
					let j = t253.trailing_zeros() as usize;
					t253 &= t253 - 1;
					let t254 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x38, t251[j]);
					t252[j] = t254;
				}
				t249 = core::mem::transmute::<[u32; 16], R<1>>(t252);
				x41 = t249;
				let t255 = splat(4294967295u32);
				let t256: R<1> = R([vceqq_u32(x41[0], t255[0])]);
				let t257: R<1> = R([vandq_u32(t233[0], t256[0])]);
				if any(&t257) {
					t241 = R([vorrq_u32(t241[0], t257[0])]);
				}
				let t258: R<1> = R([vbicq_u32(vandq_u32(t233[0], live[0]), t241[0])]);
				if any(&t258) {
					let t259 = words1(x41);
					stj_u32(t258, t255, |j| (x38 as *mut u8).add(t259[j] as usize * 1));
					let t260 = splat(8u32);
					let t261: R<1> = R([vaddq_u32(x41[0], t260[0])]);
					let t262 = splat((x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t263 = words1(t261);
					stj_u32(t258, t262, |j| (x38 as *mut u8).add(t263[j] as usize * 1));
					let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
					let t265 = bits(&t258);
					if t265 != 0 { let j = 31 - t265.leading_zeros() as usize; (x38.wrapping_add(376usize) as *mut u64).write_unaligned((t264[j] as usize).wrapping_mul(1) as u64); }
				}
				let t266: R<1> = R([vandq_u32(t233[0], live[0])]);
				let t267 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x42 = 0u32;
		't268: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t269 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, live, t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, live, x43);
		x45 = i6874341529fc457a(l, lid0, live, x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t270 = iota(x49);
			let t271 = splat(x44);
			let t272: R<1> = R([vcltq_u32(t270[0], t271[0])]);
			let t273: R<1> = R([vandq_u32(live[0], t272[0])]);
			let mut t274: R<1> = t272;
			if any(&t273) {
				let t275: R<2>;
				let t276 = bits(&t273);
				if t276.count_ones() <= 2 {
					let mut t277 = [0u32; 32];
					let mut t278 = t276;
					while t278 != 0 {
						let j = t278.trailing_zeros() as usize;
						t278 &= t278 - 1;
						let t279 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t280: u64 = t279 as u64;
						t277[j] = t280 as u32;
						t277[16 + j] = (t280 >> 32) as u32;
					}
					t275 = core::mem::transmute::<[u32; 32], R<2>>(t277);
				} else {
					t275 = iad27f547e8f12d89(l, lid0, t273, x43, t270);
				}
				let t281: R<1> = R([t275[0]]);
				let t282: R<1>;
				let t283 = bits(&t273);
				if t283.count_ones() <= 2 {
					let t284 = core::mem::transmute::<R<1>, [u32; 16]>(t281);
					let mut t285 = [0u32; 16];
					let mut t286 = t283;
					while t286 != 0 {
						let j = t286.trailing_zeros() as usize;
						t286 &= t286 - 1;
						let t287 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t284[j]);
						t285[j] = t287;
					}
					t282 = core::mem::transmute::<[u32; 16], R<1>>(t285);
				} else {
					t282 = ie753be31fd6aa15a(l, lid0, t273, x38, t281);
				}
				let t288 = splat(4294967295u32);
				let t289: R<1> = R([vceqq_u32(t282[0], t288[0])]);
				t274 = R([vbslq_u32(t273[0], t289[0], t274[0])]);
			}
			x50 = t274;
			let mut t290 = Z1;
			let t291: R<1> = R([vandq_u32(live[0], x50[0])]);
			let t292: R<1> = R([vbicq_u32(live[0], x50[0])]);
			{
				let t293 = splat(1u32);
				t290 = R([vbslq_u32(t291[0], t293[0], t290[0])]);
			}
			{
				t290 = R([vbslq_u32(t292[0], t230[0], t290[0])]);
			}
			let t294 = i7c10261a91c95018(l, lid0, live, t290, x30, x31, shared);
			x47 = x47.wrapping_add(t294);
			x48 = x48.wrapping_add(x31);
		}
		let t295 = splat(x47);
		x47 = i6b52d316c7b8e66f(l, lid0, live, t295, x30, shared);
		x51 = t230;
		let t296: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t297: R<1> = R([vandq_u32(live[0], t296[0])]);
		{
			let t298: R<1>;
			let t299 = bits(&t297);
			let mut t300 = [0u32; 16];
			let mut t301 = t299;
			while t301 != 0 {
				let j = t301.trailing_zeros() as usize;
				t301 &= t301 - 1;
				let t302 = if4a789fdf7d52a3e(l, lid0, x38, x47);
				t300[j] = t302;
			}
			t298 = core::mem::transmute::<[u32; 16], R<1>>(t300);
			x51 = R([vbslq_u32(t297[0], t298[0], x51[0])]);
		}
		x52 = i6b52d316c7b8e66f(l, lid0, live, x51, x30, shared);
		x53 = i882a268fddb8d7ab(l, lid0, live, x38, x47);
		let t303 = icdebbcf750390b4c(l, lid0, live, x38);
		let t304: u32;
		if ((x53) != (t303)) {
			t304 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t304 = 0u32;
		}
		x54 = t304;
		let t305: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i9aee94724eddf553(l, lid0, live, arg5, 12u32, t305);
		let t306: u32;
		if x55 {
			t306 = 1u32;
		} else {
			t306 = 0u32;
		}
		let t307 = splat(t306);
		let t308 = i546f9f6ad91caeb2(l, lid0, live, t307, x30, x31, shared);
		let t309 = splat(t308);
		let t310 = i6b52d316c7b8e66f(l, lid0, live, t309, x30, shared);
		if ((t310) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			i349f9384c1fb7243(l, lid0, live, x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t230;
		x58 = t230;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t230;
			let t311 = splat(4294967295u32);
			x62 = t311;
			x63 = t230;
			let t312 = iota(x60);
			let t313 = splat(x44);
			let t314: R<1> = R([vcltq_u32(t312[0], t313[0])]);
			let t315: R<1> = R([vandq_u32(live[0], t314[0])]);
			if any(&t315) {
				let t316: R<2>;
				let t317 = bits(&t315);
				if t317.count_ones() <= 2 {
					let mut t318 = [0u32; 32];
					let mut t319 = t317;
					while t319 != 0 {
						let j = t319.trailing_zeros() as usize;
						t319 &= t319 - 1;
						let t320 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
						let t321: u64 = t320 as u64;
						t318[j] = t321 as u32;
						t318[16 + j] = (t321 >> 32) as u32;
					}
					t316 = core::mem::transmute::<[u32; 32], R<2>>(t318);
				} else {
					t316 = iad27f547e8f12d89(l, lid0, t315, x43, t312);
				}
				let t322: R<1> = R([t316[0]]);
				x61 = R([vbslq_u32(t315[0], t322[0], x61[0])]);
				let t323: R<1>;
				let t324 = bits(&t315);
				if t324.count_ones() <= 2 {
					let t325 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
					let mut t326 = [0u32; 16];
					let mut t327 = t324;
					while t327 != 0 {
						let j = t327.trailing_zeros() as usize;
						t327 &= t327 - 1;
						let t328 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t325[j]);
						t326[j] = t328;
					}
					t323 = core::mem::transmute::<[u32; 16], R<1>>(t326);
				} else {
					t323 = ie753be31fd6aa15a(l, lid0, t315, x38, x61);
				}
				x62 = R([vbslq_u32(t315[0], t323[0], x62[0])]);
				let t329: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
					let t330 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t329 = R(core::array::from_fn(|r| vld1q_u32((t330 as *const u32).add(16 * r))));
				} else {
					let mut t331 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
						let t332 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t333 = (4u32 as usize) * 1;
						t331 = ldj_u32(|j| t332.add(j * t333) as *const u8);
					} else {
						let t334: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t335 = ix_on(t315, t334);
						t331 = ld_u32(x37 as *const u8, t335, 1);
					}
					t329 = t331;
				}
				x63 = R([vbslq_u32(t315[0], t329[0], x63[0])]);
			}
			let t336: R<1> = R([vceqq_u32(x62[0], t311[0])]);
			let t337 = splat(x44);
			let t338: R<1> = R([vcltq_u32(t312[0], t337[0])]);
			x64 = R([vandq_u32(t338[0], t336[0])]);
			let mut t339 = Z1;
			let t340: R<1> = R([vandq_u32(live[0], x64[0])]);
			let t341: R<1> = R([vbicq_u32(live[0], x64[0])]);
			{
				let t342 = splat(1u32);
				t339 = R([vbslq_u32(t340[0], t342[0], t339[0])]);
			}
			{
				t339 = R([vbslq_u32(t341[0], t230[0], t339[0])]);
			}
			let t343 = id8f6ecd9da71ea73(l, lid0, live, t339, x30, x31, shared);
			let t344 = iota(0u32);
			let t345 = ix_on(live, t344);
			x65_0 = ld_u32((t343.as_ptr() as *const u8) as *const u8, t345, 8);
			let t346 = ix_on(live, t344);
			x65_4 = ld_u32((t343.as_ptr() as *const u8).wrapping_add(4) as *const u8, t346, 8);
			let t347 = id8f6ecd9da71ea73(l, lid0, live, x63, x30, x31, shared);
			let t348 = ix_on(live, t344);
			x66_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t348, 8);
			let t349 = ix_on(live, t344);
			x66_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t349, 8);
			let t350 = splat(x52);
			let t351: R<1> = R([vcltq_u32(x58[0], t350[0])]);
			let mut t352 = Z1;
			let t353: R<1> = R([vandq_u32(live[0], t351[0])]);
			let t354: R<1> = R([vbicq_u32(live[0], t351[0])]);
			{
				let t355 = splat(x52);
				let t356: R<1> = R([vsubq_u32(t355[0], x58[0])]);
				let t357: R<1> = R([vcltq_u32(t356[0], x65_4[0])]);
				let mut t358 = Z1;
				let t359: R<1> = R([vandq_u32(t353[0], t357[0])]);
				let t360: R<1> = R([vbicq_u32(t353[0], t357[0])]);
				{
					let t361 = splat(x52);
					let t362: R<1> = R([vsubq_u32(t361[0], x58[0])]);
					t358 = R([vbslq_u32(t359[0], t362[0], t358[0])]);
				}
				{
					t358 = R([vbslq_u32(t360[0], x65_4[0], t358[0])]);
				}
				t352 = R([vbslq_u32(t353[0], t358[0], t352[0])]);
			}
			{
				t352 = R([vbslq_u32(t354[0], t230[0], t352[0])]);
			}
			x67 = t352;
			let t363: R<1> = R([vceqq_u32(t229[0], t230[0])]);
			let t364: R<1> = R([vandq_u32(live[0], t363[0])]);
			{
				x68 = 0u32;
				let mut t365 = t364;
				loop {
					let t366 = splat(x68);
					let t367: R<1> = R([vcltq_u32(t366[0], x67[0])]);
					t365 = R([vandq_u32(t365[0], t367[0])]);
					if !any(&t365) { break; }
					x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t365) { (shared_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
					if any(&t365) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t368: R<1> = R([vandq_u32(t365[0], live[0])]);
					let t369 = x68;
					x68 = x68.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t370 = splat(x44);
			let t371: R<1> = R([vcltq_u32(t312[0], t370[0])]);
			let t372: R<1> = R([vandq_u32(live[0], t371[0])]);
			if any(&t372) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t373: R<1> = R([vcneq_u32(x62[0], t311[0])]);
				let mut t374 = Z1;
				let t375: R<1> = R([vandq_u32(t372[0], t373[0])]);
				let t376: R<1> = R([vbicq_u32(t372[0], t373[0])]);
				{
					t374 = R([vbslq_u32(t375[0], x62[0], t374[0])]);
				}
				if any(&t376) {
					let t377 = splat(x52);
					let t378: R<1> = R([vcltq_u32(x70[0], t377[0])]);
					let mut t379 = Z1;
					let t380: R<1> = R([vandq_u32(t376[0], t378[0])]);
					let t381: R<1> = R([vbicq_u32(t376[0], t378[0])]);
					if any(&t380) {
						let t382 = splat(1u32);
						let t383: R<1> = R([vaddq_u32(t382[0], x65_0[0])]);
						let t384 = ix_on(t380, t383);
						let t385 = shared_x28 as *const u32;
						let mut t386 = Z1;
						let t387 = words1(t384);
						t386 = ldj_u32(|j| t385.add(t387[j] as usize) as *const u8);
						t379 = R([vbslq_u32(t380[0], t386[0], t379[0])]);
					}
					{
						let t388 = splat(x52);
						let t389: R<1> = R([vsubq_u32(x70[0], t388[0])]);
						let t390 = splat(x46);
						let t391: R<1> = R([vmulq_u32(t389[0], t390[0])]);
						let t392 = splat(x56);
						let t393: R<1> = R([vaddq_u32(t392[0], t391[0])]);
						t379 = R([vbslq_u32(t381[0], t393[0], t379[0])]);
					}
					t374 = R([vbslq_u32(t376[0], t379[0], t374[0])]);
				}
				x71 = t374;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t394 = splat(4u32);
				let t395: R<1> = R([vaddq_u32(x71[0], t394[0])]);
				let t396 = words1(t395);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t396[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t397 = splat(0u16 as u32);
					let t398 = words1(x71);
					stj_u16(t372, t397, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t398[j] as usize * 1));
					let t399 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t400 = splat(24u32);
				let t401: R<1> = R([vaddq_u32(x71[0], t400[0])]);
				let t402 = splat(8u32);
				let t403 = words1(t401);
				stj_u32(t372, t402, |j| (x38 as *mut u8).add(t403[j] as usize * 1));
				let t404 = splat(28u32);
				let t405: R<1> = R([vaddq_u32(x71[0], t404[0])]);
				let t406 = words1(t405);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t406[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t407: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t408: R<1>;
					let t409 = bits(&t372);
					if t409.count_ones() <= 2 {
						let t410 = core::mem::transmute::<R<1>, [u32; 16]>(t407);
						let mut t411 = [0u32; 16];
						let mut t412 = t409;
						while t412 != 0 {
							let j = t412.trailing_zeros() as usize;
							t412 &= t412 - 1;
							let t413 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t410[j], x74);
							t411[j] = t413;
						}
						t408 = core::mem::transmute::<[u32; 16], R<1>>(t411);
					} else {
						t408 = i62bb23e3987d8d8f(l, lid0, t372, x37, x44, x45, t407, x74);
					}
					let t414: R<1>;
					let t415 = bits(&t372);
					if t415.count_ones() <= 2 {
						let t416 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
						let mut t417 = [0u32; 16];
						let mut t418 = t415;
						while t418 != 0 {
							let j = t418.trailing_zeros() as usize;
							t418 &= t418 - 1;
							let t419 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t416[j], x74);
							t417[j] = t419;
						}
						t414 = core::mem::transmute::<[u32; 16], R<1>>(t417);
					} else {
						t414 = i62bb23e3987d8d8f(l, lid0, t372, x37, x44, x45, x72, x74);
					}
					let t420: R<1> = R([vsubq_u32(t408[0], t414[0])]);
					let t421 = splat(32u32);
					let t422: R<1> = R([vaddq_u32(x71[0], t421[0])]);
					let t423 = splat(4u32.wrapping_mul(x74));
					let t424: R<1> = R([vaddq_u32(t422[0], t423[0])]);
					let t425 = words1(t424);
					stj_u32(t372, t420, |j| (x38 as *mut u8).add(t425[j] as usize * 1));
					let t426 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t427 = words1(x71);
				stj_u32(t372, x61, |j| (x38 as *mut u8).add(t427[j] as usize * 1));
				let t428: R<1> = R([vandq_u32(t372[0], x64[0])]);
				if any(&t428) {
					i21ebaf69a2308f27(l, lid0, t428, x38, x71);
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x59 = x59.wrapping_add(x31);
		}
		let t429: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t430: R<1> = R([vandq_u32(live[0], t429[0])]);
		{
			if any(&t430) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
			if ((x47) > (x52)) {
				if any(&t430) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia464821b9e2e0d83(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ieaecf07ae2b3e9cb(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i7deed25666474719(l, lid0, live, x0b, x0i, t0);
	res = i6f65989250b28feb(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `wave_filter_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia48bbb99f7289c7f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i48feed2197afe5d5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i48feed2197afe5d5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `delta_sort_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a1ab86f8177c7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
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

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4c1d4f3cd918378(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(32usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia538c97e4cfbc9b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ch_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571c110b6cd7139(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 12u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x4.wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
		x6 = 0u32;
		't1: loop {
			if !(x6 < x5) { break; }
			x7 = x4.wrapping_add(8u32).wrapping_add(4u32.wrapping_mul(x6));
			if ((x7) >= (x2)) {
				res = 4294967295u32;
				return res;
			}
			let mut t2: bool = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			if t2 {
				let t3 = i0adfd6447a528047(l, lid0, live, x0, x1, x7.wrapping_add(2u32));
				t2 = t3 == x3;
			}
			if t2 {
				res = x7;
				return res;
			}
			let t4 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(8u32.wrapping_add(4u32.wrapping_mul(x5)));
	}
	res = 4294967295u32;
	return res;
}

/// `wave_gate_gate_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia576ca126ccca37c(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: bool = false;
	let mut x38: bool = false;
	let mut x39: u32 = 0;
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: bool = false;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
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
		x33 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x34 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let mut t12: bool = x34 == 4u32;
		if !t12 {
			t12 = x34 == 3u32;
		}
		if t12 {
			let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i95883d5f5c3defea(l, lid0, live, t13);
			let t15 = i9aee94724eddf553(l, lid0, live, arg5, 10u32, 384u32.wrapping_add(4u32.wrapping_mul(t14)) as u64);
			if !(t15) {
				return;
			}
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
			if ((x34) == (3u32)) {
				return;
			}
		}
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t17: bool = (x36.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
		if !t17 {
			t17 = (x36.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
		}
		if t17 {
			return;
		}
		if (((x36.wrapping_add(324usize) as *const u32).read_unaligned()) != (0u32)) {
			(x36.wrapping_add(356usize) as *mut u32).write_unaligned(1u32);
			return;
		}
		x37 = 0i32 != 0;
		x38 = 0i32 != 0;
		x39 = 0u32;
		't18: loop {
			if !(x39 < 8u32) { break; }
			't19: {
				let t20 = i793a484afe7d18bd(l, lid0, live, x35, x33.wrapping_mul(8u32).wrapping_add(x39));
				if !(t20) {
					break 't19;
				}
				let t21: u32 = (arg1.wrapping_add((2u32.wrapping_add(x39) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				x40 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), t21);
				x41 = i9d717b69ec7f538a(l, lid0, live, x40);
				let t22: u32;
				if x41 {
					t22 = idb16c44b2d552bb4(l, lid0, live, x40);
				} else {
					t22 = 0u32;
				}
				x42 = t22;
				let t23: u32;
				if x41 {
					t23 = (x40.wrapping_add(340usize) as *const u32).read_unaligned();
				} else {
					t23 = 0u32;
				}
				x43 = t23;
				x44 = 384u32.wrapping_add(8u32.wrapping_mul(x39));
				x45 = (x36.wrapping_add((x44.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x43) > (0u32)) {
					x38 = 1i32 != 0;
				}
				if ((x42) > (x45)) {
					x37 = 1i32 != 0;
				}
				if ((x34) == (2u32)) {
					(x36.wrapping_add((x44 as u64) as usize) as *mut u32).write_unaligned(x45);
					(x36.wrapping_add((x44.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x42);
				}
			}
			let t24 = x39;
			x39 = x39.wrapping_add(1u32);
		}
		if ((x34) == (2u32)) {
			return;
		}
		if x38 {
			(x36.wrapping_add(356usize) as *mut u32).write_unaligned(2u32);
			return;
		}
		if (((x36.wrapping_add(364usize) as *const u32).read_unaligned()) == (1u32)) {
			x46 = (x36.wrapping_add(372usize) as *const u32).read_unaligned();
			(x36.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			if ((x46) != (0u32)) {
				(x36.wrapping_add(368usize) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(x46));
			} else {
				(x36.wrapping_add(364usize) as *mut u32).write_unaligned(2u32);
			}
		} else {
			(x36.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			if !(x37) {
				(x36.wrapping_add(356usize) as *mut u32).write_unaligned(1u32);
				return;
			}
		}
		(x36.wrapping_add(352usize) as *mut u32).write_unaligned((x36.wrapping_add(352usize) as *const u32).read_unaligned().wrapping_add(1u32));
	}
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5b8a71cdd148d8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i4cd8e68a7e862582(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = splat(x2);
		let t9: R<1> = R([vcgeq_u32(t8[0], x4_44[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			let t11 = splat(x2);
			let t12: R<1> = R([vcltq_u32(t11[0], x4_48[0])]);
			let mut t13 = Z1;
			let t14: R<1> = R([vandq_u32(t10[0], t12[0])]);
			let t15: R<1> = R([vbicq_u32(t10[0], t12[0])]);
			{
				t13 = R([vbslq_u32(t14[0], x3[0], t13[0])]);
			}
			{
				t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
			}
			res = R([vbslq_u32(t10[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t16) {
			x3 = x4_52;
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ix_entry`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5efe7b374f5c47b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia61882040312d92d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i43d92abf1617c067(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(15);
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `intern_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6afb7b060f5c6fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

