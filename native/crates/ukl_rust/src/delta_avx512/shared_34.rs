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

/// `chains_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia475ae2dfdb10568(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		let t12: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t13 = cat_w(lo(t12), Z1);
		let t14 = ia3080672d13df3c3(l, lid0, live, arg5, 10u32, t13);
		let t15: R<1> = R([vmvnq_u32(t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		{
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		if any(&live) {
			let t17 = i83ecb9c5bea80814(l, lid0, live, t0.as_ptr(), arg2);
			let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i36c075f5739cc7c3(l, lid0, live, t17.as_ptr(), t18, x32);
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

/// `wave_filter_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5154daaf0a5ddec(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut x39 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<1> = R([vshlq_u32(x35[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(5u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = i658c08ff96545426(l, lid0, live, x33, t20, x34, x32, x36, 5u32);
			let t21 = splat(4294967295u32);
			let t22: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			{
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			if any(&live) {
				let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i556270d6317fc0ac(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = i73dc56f703b16cdf(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				if any(&t29) {
					let t31: R<2>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[16 + j] = (t36 >> 32) as u32;
						}
						t31 = core::mem::transmute::<[u32; 32], R<2>>(t33);
					} else {
						let t37 = i3263a9b19f7c8ac8(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t31[r], t28[r])));
				}
				if any(&t30) {
					let t38: R<2>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 32];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[16 + j] = (t43 >> 32) as u32;
						}
						t38 = core::mem::transmute::<[u32; 32], R<2>>(t40);
					} else {
						let t44 = i3263a9b19f7c8ac8(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t38[r], t28[r])));
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51: R<1> = R([vandq_u32(x35[0], t50[0])]);
				let t52 = i1e410ff41a00678a(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 5u32, x39, t51);
			}
		}
	}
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

/// `wave_filter_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59635026a81b7c7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i658c08ff96545426(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 5u32);
		let t13 = splat(4294967295u32);
		let t14: R<1> = R([vceqq_u32(x35[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i556270d6317fc0ac(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z1;
			x37 = id87ac933e858b9ad(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 5u32, t23, t24);
			let t25 = splat(1342177280u32);
			let t26: R<1> = R([vorrq_u32(t25[0], x37[0])]);
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i5eb6b67aede8ef98(l, lid0, live, t27, t1, t28);
			let t30 = words1(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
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

/// `merge_enc_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia696adfabfbf7ff5(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i9c84a482678b7404(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = i01dafae6215df449(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		id00007ea5a605396(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x32);
	}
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

/// `enc_sample`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6d510bb0267a67e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> [u8; 88] {
    let a0: *const u8 = (x0.wrapping_add(240usize) as *const *const u8).read_unaligned();
	let mut x6 = [0u8; 88];
	let mut x5: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x9, mut x10] = [Z1; 2];
	let [mut x11, mut x12, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 6];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	x5 = a0;
	let t0 = i39241de8744e7968(l, lid0, live, x5, x4);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x6.as_mut_ptr() as *const u8) as *mut u8, 88); }
	((x6.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x6.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t1 = i657546445d0f8f16(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x6.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t2 = i80c55c8148687ae7(l, lid0, live);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x6.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x6.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x6.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	let t3 = i71854d566a2ea27c(l, lid0, live, x3);
	((x6.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(t3);
	x7 = 0u32;
	loop {
		if !(x7 < x3) { break; }
		x8 = x7.checked_div(128u32).unwrap_or(0);
		let mut t4 = live;
		loop {
			let t5: R<1>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), x7.wrapping_add(256u32), x3);
					t7[j] = t9;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
			} else {
				let t10 = if2bb1c37882e3a77(l, lid0, t4, x7.wrapping_add(256u32), x3);
				t5 = splat(t10);
			}
			let t11 = splat(x8.wrapping_mul(128u32));
			let t12: R<1> = R([vcltq_u32(t11[0], t5[0])]);
			t4 = R([vandq_u32(t4[0], t12[0])]);
			if !any(&t4) { break; }
			let t13: R<1>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 16];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x1, x8, x2);
					t15[j] = t17;
				}
				t13 = core::mem::transmute::<[u32; 16], R<1>>(t15);
			} else {
				let t18 = i4d3fc0f9a8c091bd(l, lid0, t4, x0.wrapping_add(240usize), x1, x8, x2);
				t13 = splat(t18);
			}
			x9 = t13;
			let t19: R<1>;
			let t20 = bits(&t4);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 16];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 128u32, x3.wrapping_sub(x8.wrapping_mul(128u32)));
					t21[j] = t23;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				let t24 = if2bb1c37882e3a77(l, lid0, t4, 128u32, x3.wrapping_sub(x8.wrapping_mul(128u32)));
				t19 = splat(t24);
			}
			x10 = t19;
			let t25 = ix_on(t4, x9);
			x11 = ld_u64(x5 as *const u8, t25, 1);
			let t26 = splat(8u32);
			let t27: R<1> = R([vaddq_u32(x9[0], t26[0])]);
			let t28 = ix_on(t4, t27);
			x12 = ld_u64(x5 as *const u8, t28, 1);
			let t29 = splat(16u32);
			let t30: R<1> = R([vaddq_u32(x9[0], t29[0])]);
			let t31 = ix_on(t4, t30);
			x13_0 = ld_u64(x5 as *const u8, t31, 1);
			let t32 = splat(24u32);
			let t33: R<1> = R([vaddq_u32(x9[0], t32[0])]);
			let t34 = ix_on(t4, t33);
			x13_8 = ld_u64(x5 as *const u8, t34, 1);
			let t35 = splat(32u32);
			let t36: R<1> = R([vaddq_u32(x9[0], t35[0])]);
			let t37 = ix_on(t4, t36);
			x14_0 = ld_u64(x5 as *const u8, t37, 1);
			let t38 = splat(40u32);
			let t39: R<1> = R([vaddq_u32(x9[0], t38[0])]);
			let t40 = ix_on(t4, t39);
			x14_8 = ld_u64(x5 as *const u8, t40, 1);
			let t41 = lt64s(x11, splat64(((x6.as_mut_ptr() as *const u8) as *const i64).read_unaligned() as u64));
			let mut t42 = Z2;
			let t43: R<1> = R([vandq_u32(t4[0], t41[0])]);
			let t44: R<1> = R([vbicq_u32(t4[0], t41[0])]);
			{
				t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x11[r], t42[r])));
			}
			{
				let t45 = splat64(((x6.as_mut_ptr() as *const u8) as *const i64).read_unaligned() as u64);
				t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t45[r], t42[r])));
			}
			let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
			let t47 = bits(&t4);
			if t47 != 0 { let j = 31 - t47.leading_zeros() as usize; ((x6.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t46[16 + j] as u64) << 32 | t46[j] as u64) as i64); }
			let t48 = lt64s(splat64(((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned() as u64), x12);
			let mut t49 = Z2;
			let t50: R<1> = R([vandq_u32(t4[0], t48[0])]);
			let t51: R<1> = R([vbicq_u32(t4[0], t48[0])]);
			{
				t49 = R(core::array::from_fn(|r| vbslq_u32(t50[0], x12[r], t49[r])));
			}
			{
				let t52 = splat64(((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned() as u64);
				t49 = R(core::array::from_fn(|r| vbslq_u32(t51[0], t52[r], t49[r])));
			}
			let t53 = core::mem::transmute::<R<2>, [u32; 32]>(t49);
			let t54 = bits(&t4);
			if t54 != 0 { let j = 31 - t54.leading_zeros() as usize; ((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t53[16 + j] as u64) << 32 | t53[j] as u64) as i64); }
			let t55 = lt64s(splat64(((x6.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned() as u64), x11);
			let mut t56 = Z2;
			let t57: R<1> = R([vandq_u32(t4[0], t55[0])]);
			let t58: R<1> = R([vbicq_u32(t4[0], t55[0])]);
			{
				t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], x11[r], t56[r])));
			}
			{
				let t59 = splat64(((x6.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned() as u64);
				t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t59[r], t56[r])));
			}
			let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
			let t61 = bits(&t4);
			if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x6.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t60[16 + j] as u64) << 32 | t60[j] as u64) as i64); }
			let mut t62 = [[0u8; 16]; 16];
			let t63 = core::mem::transmute::<R<2>, [u32; 32]>(x13_0);
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(x13_8);
			for j in 0..16 { (t62[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t63[16 + j] as u64) << 32 | t63[j] as u64); (t62[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64); }
			let t65 = ie97842eeb0c3f5ff(l, lid0, t4, (x6.as_mut_ptr() as *const u8).wrapping_add(40usize), t62.as_ptr() as *const u8, 0u32);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
			for j in 0..16 { if t66[j] != 0 { core::ptr::copy(((t65.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), (x6.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); } }
			let mut t67 = [[0u8; 16]; 16];
			let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x14_0);
			let t69 = core::mem::transmute::<R<2>, [u32; 32]>(x14_8);
			for j in 0..16 { (t67[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t68[16 + j] as u64) << 32 | t68[j] as u64); (t67[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t69[16 + j] as u64) << 32 | t69[j] as u64) as i64); }
			let t70 = i429a9dc3d6d9e3e5(l, lid0, t4, (x6.as_mut_ptr() as *const u8).wrapping_add(56usize), t67.as_ptr() as *const u8, 0u32);
			let t71 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
			for j in 0..16 { if t71[j] != 0 { core::ptr::copy(((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), (x6.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); } }
			let t72 = splat(56u32);
			let t73: R<1> = R([vaddq_u32(x9[0], t72[0])]);
			let t74 = ix_on(t4, t73);
			let t75 = ld_u32(x5 as *const u8, t74, 1);
			let t76 = splat(65535u32);
			let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
			let t78 = splat(((x6.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
			let t79: R<1> = R([vaddq_u32(t78[0], t77[0])]);
			let t80 = bits(&t4);
			if t80 != 0 {
			    let j = 31 - t80.leading_zeros() as usize;
			    ((x6.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t79)[j]);
			}
			let t81 = x12 - x11;
			let t82: R<1>;
			let t83 = bits(&t4);
			if t83.count_ones() <= 2 {
				let t84 = core::mem::transmute::<R<2>, [u32; 32]>(t81);
				let mut t85 = [0u32; 16];
				let mut t86 = t83;
				while t86 != 0 {
					let j = t86.trailing_zeros() as usize;
					t86 &= t86 - 1;
					let t87 = ib888c62cc25f3a1c(l, lid0, splat(u32::MAX), (t84[16 + j] as u64) << 32 | t84[j] as u64);
					t85[j] = t87;
				}
				t82 = core::mem::transmute::<[u32; 16], R<1>>(t85);
			} else {
				t82 = i998f3cd8644295dd(l, lid0, t4, t81);
			}
			let t88: R<1> = R([x10[0]]);
			let t89: R<1> = R([t82[0]]);
			let t90 = cat_w(t88, Z1) * cat_w(t89, Z1);
			let t91 = splat64(((x6.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned()) + t90;
			let t92 = core::mem::transmute::<R<2>, [u32; 32]>(t91);
			let t93 = bits(&t4);
			if t93 != 0 { let j = 31 - t93.leading_zeros() as usize; ((x6.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t92[16 + j] as u64) << 32 | t92[j] as u64); }
			let t94: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t95 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		x7 = x7.wrapping_add(2048u32);
	}
	res = ((x6.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `own_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6f6d5804bcd194c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z1; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t15, 80);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t17, 80);
				let t19: R<1> = R([vcltq_u32(x3[0], t18[0])]);
				t16 = R([vandq_u32(t16[0], t19[0])]);
				if !any(&t16) { break; }
				let t20 = if4d8394a124448a5(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21: R<1> = R([vandq_u32(t16[0], t20[0])]);
				{
					res = R([vbslq_u32(t21[0], x3[0], res[0])]);
					live = R([vbicq_u32(live[0], t21[0])]);
				}
				let t22: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t23 = splat(1u32);
				let t24: R<1> = R([vaddq_u32(x3[0], t23[0])]);
				let t25 = x3;
				x3 = t24;
				t16 = R([vandq_u32(t16[0], live[0])]);
			}
			let t26: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = R([vbslq_u32(t26[0], t27[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 80);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 80);
			let t32: R<1>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
				let mut t35 = [0u32; 16];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t34[16 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, 112u32, 8u32);
					t35[j] = t37;
				}
				t32 = core::mem::transmute::<[u32; 16], R<1>>(t35);
			} else {
				let t38 = splat(112u32);
				t32 = i9b1c3f4b861184ea(l, lid0, live, t31, t38, 8u32);
			}
			let t39: R<1> = R([t32[0]]);
			x4 = t29 + cat_w(t39, Z1);
			let t40 = addrs_w(x4, live);
			let t41 = x4 + splat64(0u64);
			let t42: [usize; 16] = core::array::from_fn(|j| t40[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t43 = x4 + splat64(4u64);
			let t44: [usize; 16] = core::array::from_fn(|j| t40[j].wrapping_add(4u64 as u64 as usize));
			let t45 = ldj_u32(|j| (t44[j] as *const u8) as *const u8);
			let t46: R<1> = R([vcneq_u32(t45[0], t12[0])]);
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let t48 = x4 + splat64(8u64);
				let t49: [usize; 16] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t49[j] as *const u8) as *const u8);
				x7 = ifa9277999591ae87(l, lid0, t47, x0b, x0i, x2, x6);
				let t50 = ix_on(t47, t0);
				x8 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t50, 80);
				let t51 = ix_on(t47, t0);
				x9 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t51, 80);
				let mut t52 = t47;
				loop {
					let t53: R<1> = R([vcltq_u32(x8[0], x9[0])]);
					t52 = R([vandq_u32(t52[0], t53[0])]);
					if !any(&t52) { break; }
					let t54: R<1> = R([vaddq_u32(x8[0], x9[0])]);
					x10 = R([vshlq_u32(t54[0], vdupq_n_s32(-1))]);
					let t55 = i6f65989250b28feb(l, lid0, t52, x1b, x1i, x10, x6);
					let t56 = lt64s(t55, x7);
					let t57: R<1> = R([vandq_u32(t52[0], t56[0])]);
					{
						let t58 = splat(1u32);
						let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
						x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
					}
					let t60: R<1> = R([vbicq_u32(t52[0], t56[0])]);
					{
						x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
					}
				}
				let mut t61 = t47;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t62, 80);
					let t64: R<1> = R([vcltq_u32(x8[0], t63[0])]);
					let t65: R<1> = R([vandq_u32(t61[0], t64[0])]);
					let mut t66: R<1> = t64;
					if any(&t65) {
						let t67 = i6f65989250b28feb(l, lid0, t65, x1b, x1i, x8, x6);
						let t68 = eq64(t67, x7);
						t66 = R([vbslq_u32(t65[0], t68[0], t66[0])]);
					}
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t69 = if4d8394a124448a5(l, lid0, t61, x0b, x0i, x1b, x1i, x8, x2);
					let t70: R<1> = R([vandq_u32(t61[0], t69[0])]);
					{
						res = R([vbslq_u32(t70[0], x8[0], res[0])]);
						live = R([vbicq_u32(live[0], t70[0])]);
					}
					let t71: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t72 = splat(1u32);
					let t73: R<1> = R([vaddq_u32(x8[0], t72[0])]);
					let t74 = x8;
					x8 = t73;
					t61 = R([vandq_u32(t61[0], live[0])]);
				}
				let t75: R<1> = R([vandq_u32(t47[0], live[0])]);
				if any(&t75) {
					let t76 = splat(4294967295u32);
					res = R([vbslq_u32(t75[0], t76[0], res[0])]);
					live = R([vbicq_u32(live[0], t75[0])]);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t77 = live;
				loop {
					let t78 = splat(x12);
					let t79: R<1> = R([vcltq_u32(t78[0], x5[0])]);
					t77 = R([vandq_u32(t77[0], t79[0])]);
					if !any(&t77) { break; }
					let t80 = ix_on(t77, t0);
					let t81 = ld_u64(x1b as *const u8, t80, 80);
					let t82 = x4 + splat64(8u64);
					let t83: [usize; 16] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
					let t84 = t82 + splat64(2u32.wrapping_mul(x12) as u64);
					let t85: [usize; 16] = core::array::from_fn(|j| t83[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t86 = ldj_u16(|j| (t85[j] as *const u8) as *const u8);
					let t87 = ifa9277999591ae87(l, lid0, t77, x0b, x0i, x2, t86);
					let t88 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t77)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t81)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x11)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t87)))));
					x11 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t88[r], x11[r])));
					let t89: R<1> = R([vandq_u32(t77[0], live[0])]);
					let t90 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t91 = ix_on(live, t0);
				let t92 = ld_u64(x1b as *const u8, t91, 80);
				x13 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_group(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t92)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x11)))));
				x14 = 0u32;
				let mut t93 = live;
				loop {
					let t94: R<1> = R([x13[0]]);
					let t95 = splat(x14);
					let t96: R<1> = R([vcltq_u32(t95[0], t94[0])]);
					t93 = R([vandq_u32(t93[0], t96[0])]);
					if !any(&t93) { break; }
					let t97 = ix_on(t93, t0);
					let t98 = ld_u64(x1b as *const u8, t97, 80);
					let t99 = shr64(x13, 32u64 as u32);
					let t100: R<1> = R([t99[0]]);
					let t101 = splat(x14);
					let t102: R<1> = R([vaddq_u32(t100[0], t101[0])]);
					x15 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_rel_group_row(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t93)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t98)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t102)))));
					let t103 = if4d8394a124448a5(l, lid0, t93, x0b, x0i, x1b, x1i, x15, x2);
					let t104: R<1> = R([vandq_u32(t93[0], t103[0])]);
					{
						res = R([vbslq_u32(t104[0], x15[0], res[0])]);
						live = R([vbicq_u32(live[0], t104[0])]);
					}
					let t105: R<1> = R([vandq_u32(t93[0], live[0])]);
					let t106 = x14;
					x14 = x14.wrapping_add(1u32);
					t93 = R([vandq_u32(t93[0], live[0])]);
				}
				if any(&live) {
					let t107 = splat(4294967295u32);
					res = R([vbslq_u32(live[0], t107[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia70517574e3027a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 40u32);
	let t1 = i0678b266823c81a9(l, lid0, live, x0, x1, x2, 0u32);
	x5 = x4.wrapping_mul(t0).wrapping_add(t1);
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t2 = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 4u32);
	x6 = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(t2.wrapping_sub(x4.wrapping_shl(10u32 as u32))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(1024u32)).0;
	let t3 = i0678b266823c81a9(l, lid0, live, x0, x1, x2, x3);
	res = x5.wrapping_add(x6.wrapping_mul(t3));
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia74546467c0ccf69(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 40u32);
	let t1: R<1> = R([vmulq_u32(x4[0], t0[0])]);
	let t2 = ifb3e1ed0040b7a70(l, lid0, live, x0, &mut (*x1), x2, 0u32);
	x5 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t3 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 4u32);
	let t4: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	x6 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(1024u32))));
	let t6 = ifb3e1ed0040b7a70(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t7: R<1> = R([vmulq_u32(x6[0], t6[0])]);
	res = R([vaddq_u32(x5[0], t7[0])]);
	return res;
}

/// `merge_pscan_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia746519cfb43e950(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `ch_loc`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia74b283322bfa4b0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 | x1.wrapping_shl(8u32 as u32)) | x2.wrapping_shl(16u32 as u32);
	return res;
}

/// `merge_xpasses_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia74db4589d446a0f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							idc2664276807d1d5(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 16];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i65d1e6e242159f66(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 16];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = ia123f6f6ca1233b7(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = ia123f6f6ca1233b7(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						idc2664276807d1d5(l, lid0, x30, ph, t49[j]);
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
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `runs_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia753b3d7000d7a5e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t1 = i115fef5e94801565(l, lid0, live, x0, x1);
	let t2: R<1> = R([vshlq_n_u32::<2>(t1[0])]);
	let t3: R<1> = R([vshrq_n_u32::<30>(t1[0])]);
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t5)))));
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
	res = R([vceqq_u32(t6[0], t8[0])]);
	return res;
}

/// `delta_begin_runs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia76c3198d4ef67f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = ic48bd467b4119623(l, lid0, live, x0, x1);
	x3 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	(x0.wrapping_add(328usize) as *mut u32).write_unaligned(810440018u32);
	(x0.wrapping_add(332usize) as *mut u32).write_unaligned(x2);
	(x0.wrapping_add(336usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(340usize) as *mut u32).write_unaligned(0u32);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, 1032u64);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t0: u64;
		if ((x5) < (x3)) {
			t0 = x4;
		} else {
			t0 = 0u64;
		}
		(x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned(t0);
		if ((x5) < (x3)) {
			let t1: u32;
			if (((((x0.wrapping_add((((376u32).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
				t1 = 8u32;
			} else {
				t1 = 4u32;
			}
			x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add((t1 as u64).wrapping_mul(x2 as u64)));
		}
		let t2 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(600usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	(x0.wrapping_add(608usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x2 as u64)));
	x6 = i146fdf561b41165f(l, lid0, live, x2 as u64);
	(x0.wrapping_add(616usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	(x0.wrapping_add(624usize) as *mut u64).write_unaligned(x4);
	x4 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		let mut t3: bool = x7 < x3;
		if t3 {
			t3 = i67207689baed5b99(l, lid0, live, x0, x7);
		}
		x8 = t3;
		let t4: u64;
		if x8 {
			t4 = x4;
		} else {
			t4 = 0u64;
		}
		(x0.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *mut u64).write_unaligned(t4);
		if x8 {
			let t5 = i6d83eb77cf3ec40b(l, lid0, live, x4.wrapping_add(4u64.wrapping_mul(x6)));
			x4 = i6d83eb77cf3ec40b(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2 as u64)));
		}
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	(x0.wrapping_add(632usize) as *mut u32).write_unaligned(x6.wrapping_sub(1u64) as u32);
	x9 = 0u32;
	loop {
		if !(x9 < 16u32) { break; }
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(4294967295u32);
		(x0.wrapping_add((776u32.wrapping_add(16u32.wrapping_mul(x9)).wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t7 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	(x0.wrapping_add(636usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(640usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(644usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(x4.wrapping_sub(320u64));
}

