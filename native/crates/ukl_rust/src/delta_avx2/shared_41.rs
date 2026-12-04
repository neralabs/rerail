//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `runs_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f53a26b360f1502(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v187: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v225: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v322: R<1>;
	let mut v183: R<1>;
	let mut v265: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: R<1>;
	let mut v300: R<1>;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = (l64(a0)[first(&v18)] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i341adae05c0af1bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<1, 2>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v63 = { let a = l64(v62); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let a = l64(v62); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = i0b1f1729506d293d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]));
					sta_u32(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, splat(0u32 as u32));
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(v131, v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v131)), R([vdupq_n_u32(0); 1]))), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v152 = v144;
											v153 = add64(a0, v152);
											v154 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v148, a0, a1, v131);
											v164 = add64(v153, mul64(cat_w(and_r((lo::<1, 2>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v166 = { let a = l64(v164); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v148); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v167 = v152;
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v167, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v166);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v183 = bsl_r(v136, add_r(v131, splat(1u32 as u32)), v131);
										(v130, v131) = (v136, v183);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v187 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v223, v224) = (v127, splat(0u32 as u32));
						'l22: loop {
							v225 = any(&v223);
							if v225 {
								v228 = clt_r(v224, v187);
								v229 = and_r(v223, v228);
								v230 = any(&v229);
								if v230 {
									'b38: {
										v233 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v229, a0, a1, v224);
										v234 = v233;
										v238 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), v224), R([vdupq_n_u32(0); 1]))), v229);
										v240 = ceq_r(v238, splat(1u32 as u32));
										v241 = v234;
										v243 = eor_r(v241, splat64(9223372036854775808u64 as u64));
										v244 = v240;
										v245 = bic_r(v229, v244);
										v246 = lo::<1, 2>(v243);
										v250 = bsl_r(v245, eor_r(((lo::<1, 2>(v241))), splat(2147483648u32 as u32)), v246);
										v253 = bsl_r(v245, splat(0u32 as u32), (lo::<1, 2>(shr64(v243, (32u64 as u32) % 64))));
										v254 = add64(a0, splat64(776u64 as u64));
										v257 = add64(v254, cat_w(mul_r(splat(16u32 as u32), v224), R([vdupq_n_u32(0); 1])));
										v258 = { let a = l64(v257); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v229); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = clt_r(v250, v258);
										v261 = and_r(v229, v260);
										v262 = any(&v261);
										if v262 {
											{ let a = l64(v257); let xs = words1(v250); let ys = [0; 8]; let b = bits(&v261); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v268 = add64(v257, splat64(4u64 as u64));
										v269 = { let a = l64(v268); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v229); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v271 = cgt_r(v250, v269);
										v272 = and_r(v229, v271);
										v273 = any(&v272);
										if v273 {
											{ let a = l64(v268); let xs = words1(v250); let ys = [0; 8]; let b = bits(&v272); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v278 = add64(v257, splat64(8u64 as u64));
										v279 = { let a = l64(v278); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v229); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v281 = clt_r(v253, v279);
										v282 = and_r(v229, v281);
										v283 = any(&v282);
										if v283 {
											{ let a = l64(v278); let xs = words1(v253); let ys = [0; 8]; let b = bits(&v282); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v288 = add64(v257, splat64(12u64 as u64));
										v289 = { let a = l64(v288); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v229); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v291 = cgt_r(v253, v289);
										v292 = and_r(v229, v291);
										v293 = any(&v292);
										if v293 {
											{ let a = l64(v288); let xs = words1(v253); let ys = [0; 8]; let b = bits(&v292); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v230 {
										v300 = bsl_r(v229, add_r(v224, splat(1u32 as u32)), v224);
										(v223, v224) = (v229, v300);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v191 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v193 = add64(a0, v191);
					v196 = add64(v193, mul64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v198 = { let a = l64(v196); let xs = words1(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v201 = v198;
					v202 = ceq_r(v201, splat((0i64 as i32) as u32));
					v205 = and_r(v202, cne_r(a2, splat((0i64 as i32) as u32)));
					v206 = bic_r(v18, v205);
					v207 = bsl_r(v206, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v208 = cne_r(v201, splat((0i64 as i32) as u32));
					v212 = and_r(v208, ceq_r(add_r(v201, a2), splat((0i64 as i32) as u32)));
					v213 = bic_r(v18, v212);
					v217 = sub_r(v207, bsl_r(v213, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v219 = cne_r(v217, splat((0i64 as i32) as u32));
					v220 = and_r(v18, v219);
					v221 = any(&v220);
					if v221 {
						v303 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v303); let xs = words1(v217); let ys = [0; 8]; let b = bits(&v220); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v309 = mul64(v44, sx64(a2));
				v310 = add64(a0, splat64(636u64 as u64));
				v311 = lo::<1, 2>(v309);
				v312 = { let a = l64(v310); let xs = words1(v311); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v315 = clt_r(add_r(v312, v311), v312);
				v316 = bic_r(v18, v315);
				v317 = bsl_r(v316, splat(0u32 as u32), splat(1u32 as u32));
				v318 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v318); let xs = words1(add_r((lo::<1, 2>(shr64(v309, (32u64 as u32) % 64))), v317)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			}
		}
	} else {
		if93e26babfb0d99b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v38, a1, a2);
		return ;
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f804c0355479e98(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v121: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i6d588046934a5d80(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i892752cbf1ff63b9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v121 = bsl_r(v116, add_r(v98, splat(1u32 as u32)), v98);
									(v97, v98, v99) = (v116, v121, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f8e32276f7634d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v175: u32;
	let mut v183: u32;
	let mut v226: R<1>;
	let mut v222: R<2>;
	let mut v230: u64;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v237: u32;
	let mut v241: u32;
	let mut v239: u32;
	let mut v250: u32;
	let mut v242: R<2>;
	let mut v244: u64;
	let mut v247: R<2>;
	let mut v248: R<1>;
	v24 = k;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (cx.fp as u64 + 7936);
	v70 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v72 = (cx.fp as u64 + 40960);
	{ let f = [(v72 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v70 as u64) as *mut u8, 176); }
	{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v69 as u64) as *mut u8, 176); }
	v75 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v24, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v24, v111);
		v113 = bic_r(v24, v112);
		v114 = any(&v113);
		if v114 {
			'b14: {
				v126 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v69, v126);
				v129 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v69, v129);
				v131 = fla(cx.fp as u64 + 20480, 16);
				v133 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v69, v133);
				v135 = fla(cx.fp as u64 + 24320, 16);
				zro(at((cx.fp as u64 + 24320), iota(0), 16), &v113, 16);
				{ let i = words1(iota(0)); stj_u64(v113, splat64(v134 as u64), |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v138 = fla(cx.fp as u64 + 24328, 16);
				v140 = (((v134.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v113, splat(v140 as u32), |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 25088), iota(0), 16), at((cx.fp as u64 + 24320), iota(0), 16), &v113, 16);
				v144 = fla(cx.fp as u64 + 20992, 16);
				cpy(at((cx.fp as u64 + 20992), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v113, 16);
				cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 20992), iota(0), 16), &v113, 16);
				if v114 {
					v149 = 0u32;
					'l13: loop {
						v150 = fla(cx.fp as u64 + 21760, 24);
						v152 = (((v130.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v154 = v152.wrapping_sub(27u32).wrapping_add(v149);
						v155 = fla(cx.fp as u64 + 22528, 24);
						i5820270161bbd486(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v130, splat(v154 as u32));
						v157 = fla(cx.fp as u64 + 26624, 24);
						cpy(at((cx.fp as u64 + 22528), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v113, 24);
						cpy(at((cx.fp as u64 + 21760), iota(0), 24), at((cx.fp as u64 + 22528), iota(0), 24), &v113, 24);
						v160 = i77437864074e2a83(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v150);
						v161 = id62e037623f57ef3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v131, v150, v160);
						v165 = v127.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v149)) as u64)));
						v167 = ceq_r(v161, splat(4294967295u32 as u32));
						v168 = bic_r(v113, v167);
						(((v165 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v168, v161, splat(0u32 as u32)))[last(&v113)] as u32));
						if v114 {
							v175 = v149.wrapping_add(1u32);
							if v114 {
								if ((v175 < 27u32)) {
									v149 = v175;
									continue 'l13;
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
				} else {
					break 'b14;
				}
			}
			'b22: {
				if v114 {
					v183 = 0u32;
					'l21: loop {
						'b29: {
							if ((v183 != 0u32)) {
								if ((v183 != 111u32)) {
									'b34: {
										v222 = fla(cx.fp as u64 + 22016, 24);
										if ((v183 < 111u32)) {
											v237 = v183.wrapping_sub(1u32);
											v241 = v237;
											break 'b34;
										} else {
											v239 = v183.wrapping_sub(2u32);
											v241 = v239;
											break 'b34;
										}
									}
									v242 = fla(cx.fp as u64 + 22784, 24);
									id1fd6a380084c613(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v130, v241);
									v244 = (cx.fp as u64 + 26624);
									cpy(at((cx.fp as u64 + 22784), iota(0), 24), [(v244 as u64); 8], &v113, 24);
									cpy(at((cx.fp as u64 + 22016), iota(0), 24), at((cx.fp as u64 + 22784), iota(0), 24), &v113, 24);
									v247 = i77437864074e2a83(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v222);
									v248 = id62e037623f57ef3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v113, v131, v222, v247);
									v226 = v248;
									break 'b29;
								} else {
									v226 = splat(4294967295u32 as u32);
									break 'b29;
								}
							} else {
								v226 = splat(4294967295u32 as u32);
								break 'b29;
							}
						}
						v230 = v127.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v183)) as u64)));
						v232 = ceq_r(v226, splat(4294967295u32 as u32));
						v233 = bic_r(v113, v232);
						(((v230 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v233, v226, splat(0u32 as u32)))[last(&v113)] as u32));
						if v114 {
							v250 = v183.wrapping_add(1u32);
							if v114 {
								if ((v250 < 156u32)) {
									v183 = v250;
									continue 'l21;
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					}
				} else {
					break 'b22;
				}
			}
			(((v127.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v127.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `po_search`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f901d0e8ba64484(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v19: bool;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v144: bool;
	let mut v119: R<2>;
	let mut v123: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v127: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v177: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v563: R<1>;
	let mut v568: R<2>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v254: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v256: R<1>;
	let mut v560: R<1>;
	let mut v583: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v585: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v301: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v303: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v613: bool;
	let mut v295: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v620: R<2>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v615: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v337: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v372: bool;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v363: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v659: u64;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v667: R<1>;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v672: R<1>;
	let mut v676: R<2>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v685: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v556: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v429: R<2>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: u64;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: u64;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: R<2>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v549: R<2>;
	'b4: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = false;
		v32 = (l64(a0)[first(&v6)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v6, v34);
		v36 = (l64(a1)[first(&v6)] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v6, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a3)[first(&v6)] as u64);
		v43 = eq64(a3, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v6)] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v6, v48);
		v50 = orr_r(v45, v49);
		v51 = any(&v50);
		if v51 {
			(v58, v59, v60, v61, v62) = (v6, splat(0u32 as u32), v13, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v63 = any(&v58);
					if v63 {
						v72 = lda_u32(add64(a1, splat64(52u64 as u64)), v58);
						v74 = clt_r(v59, v72);
						v75 = and_r(v58, v74);
						v76 = any(&v75);
						if v76 {
							'b14: {
								v82 = ne64(and_r(shrv64(a2, and_r(lo::<1, 2>(cat_w(v59, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v83 = v82;
								v84 = bic_r(v75, v83);
								v85 = any(&v84);
								if v85 {
									v88 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v84, a0, a1, v59);
									v90 = bsl_r(v84, ceq_r(v88, R([vdupq_n_u32(0); 1])), v82);
									v93 = v90;
									break 'b14;
								} else {
									v93 = v82;
									break 'b14;
								}
							}
							'b22: {
								v94 = v93;
								v95 = and_r(v75, v94);
								v96 = bic_r(v75, v95);
								v97 = bic_r(v96, v60);
								v98 = any(&v97);
								if v98 {
									v101 = ceq_r(v61, splat(12u32 as u32));
									v102 = and_r(v97, v101);
									v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v62);
									v104 = orr_r(v60, v102);
									v105 = bic_r(v97, v95);
									v106 = bic_r(v105, v104);
									v107 = any(&v106);
									if v107 {
										v119 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v61), R([vdupq_n_u32(0); 1])));
										sta_u8(v119, v106, and_r(v59, splat(0xff)));
										v123 = bsl_r(v106, add_r(v61, splat(1u32 as u32)), v61);
										(v110, v111, v112) = (v104, v123, v103);
										break 'b22;
									} else {
										(v110, v111, v112) = (v104, v61, v103);
										break 'b22;
									}
								} else {
									(v110, v111, v112) = (v60, v61, v62);
									break 'b22;
								}
							}
							v113 = bic_r(v75, v110);
							v114 = any(&v113);
							if v114 {
								v127 = bsl_r(v113, add_r(v59, splat(1u32 as u32)), v59);
								(v58, v59, v60, v61, v62) = (v113, v127, v110, v111, v112);
								continue 'l3;
							} else {
								(v65, v66, v67) = (v110, v111, v112);
								break 'b9;
							}
						} else {
							(v65, v66, v67) = (v60, v61, v62);
							break 'b9;
						}
					} else {
						(v65, v66, v67) = (v60, v61, v62);
						break 'b9;
					}
				}
				v68 = bic_r(v6, v65);
				v69 = any(&v68);
				if v69 {
					v131 = clt_r(v66, splat(2u32 as u32));
					v132 = and_r(v68, v131);
					v133 = bsl_r(v132, splat(if false { u32::MAX } else { 0 }), v67);
					v134 = orr_r(v65, v132);
					v135 = bic_r(v68, v134);
					v136 = any(&v135);
					if v136 {
						v139 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v66.0[r], vdupq_n_u32(31))))));
						(v142, v143) = (v135, splat(0u32 as u32));
						'l19: loop {
							'b29: {
								v144 = any(&v142);
								if v144 {
									v162 = clt_r(v143, v139);
									v163 = and_r(v142, v162);
									v164 = any(&v163);
									if v164 {
										sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v143)), R([vdupq_n_u32(0); 1]))), v163, splat64(18446744073709551615u64 as u64));
										v172 = bic_r(v163, v134);
										v173 = any(&v172);
										if v173 {
											v177 = bsl_r(v172, add_r(v143, splat(1u32 as u32)), v143);
											(v142, v143) = (v172, v177);
											continue 'l19;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v146 = fla(cx.fp as u64 + 10496, 8);
							{ let i = words1(iota(0)); stj_u64(v135, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v148 = fla(cx.fp as u64 + 10752, 8);
							{ let i = words1(iota(0)); stj_u64(v135, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v150 = fla(cx.fp as u64 + 11008, 8);
							{ let i = words1(iota(0)); stj_u64(v135, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v152 = iccbca47b3525806d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v135, a0, a1, v146, v148, v150);
							v154 = ceq_r(v152, R([vdupq_n_u32(0); 1]));
							v155 = and_r(v135, v154);
							v156 = bsl_r(v155, splat(if false { u32::MAX } else { 0 }), v133);
							v157 = orr_r(v134, v155);
							v158 = bic_r(v135, v157);
							v159 = any(&v158);
							if v159 {
								v180 = ld64n((cx.fp as u64 + 10496) as u64);
								v181 = ib7b20f6475d83591(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v158, a3, a4, v66, v180);
								v183 = add_r(a4, mul_r(splat(24u32 as u32), v181));
								v185 = add64(a3, cat_w(v183, R([vdupq_n_u32(0); 1])));
								v186 = ld64n((cx.fp as u64 + 10752) as u64);
								sta_u64(v185, v158, v186);
								v190 = add64(a3, cat_w(add_r(v183, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v191 = ld64n((cx.fp as u64 + 11008) as u64);
								sta_u64(v190, v158, v191);
								v195 = add64(a3, cat_w(add_r(v183, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v196 = ld64n((cx.fp as u64 + 10496) as u64);
								sta_u64(v195, v158, v196);
								v198 = add_r(a4, splat(98304u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v181)), R([vdupq_n_u32(0); 1]))), v158, splat(4294967295u32 as u32));
								(v206, v207, v208, v209) = (v158, v181, v157, v156);
								'l34: loop {
									'b39: {
										v210 = any(&v206);
										if v210 {
											v218 = clt_r(v207, v139);
											v219 = and_r(v206, v218);
											v220 = any(&v219);
											if v220 {
												'b45: {
													v224 = add_r(a4, mul_r(splat(24u32 as u32), v207));
													v227 = lda_u64(add64(a3, cat_w(v224, R([vdupq_n_u32(0); 1]))), v219);
													v229 = eq64(v227, splat64(18446744073709551615u64 as u64));
													v230 = and_r(v219, v229);
													v231 = bic_r(v219, v230);
													v232 = bic_r(v231, v208);
													v233 = any(&v232);
													if v233 {
														v239 = lda_u64(add64(a3, cat_w(add_r(v224, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v232);
														v243 = lda_u64(add64(a3, cat_w(add_r(v224, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v232);
														(v251, v252, v253) = (v232, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l44: loop {
															'b55: {
																v254 = any(&v251);
																if v254 {
																	v259 = clt_r(v252, v66);
																	v260 = and_r(v251, v259);
																	v261 = any(&v260);
																	if v261 {
																		'b64: {
																			v268 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v252), R([vdupq_n_u32(0); 1]))), v260);
																			v269 = v268;
																			v272 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v252.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v277 = and_r(v272, eq64(and_r(shrv64(v243, and_r(lo::<1, 2>(cat_w(v268, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v278 = v277;
																			v279 = and_r(v260, v278);
																			v280 = any(&v279);
																			if v280 {
																				v283 = i9219595984fa69d7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v279, a0, a1, v269, v243);
																				v284 = bsl_r(v279, v283, v277);
																				v287 = v284;
																				break 'b64;
																			} else {
																				v287 = v277;
																				break 'b64;
																			}
																		}
																		v288 = v287;
																		v289 = and_r(v260, v288);
																		v290 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v253);
																		v291 = bic_r(v260, v208);
																		v292 = any(&v291);
																		if v292 {
																			v295 = bsl_r(v291, add_r(v252, splat(1u32 as u32)), v252);
																			(v251, v252, v253) = (v291, v295, v290);
																			continue 'l44;
																		} else {
																			v256 = v290;
																			break 'b55;
																		}
																	} else {
																		v256 = v253;
																		break 'b55;
																	}
																} else {
																	v256 = v253;
																	break 'b55;
																}
															}
															(v298, v299, v300) = (v232, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
															'l60: loop {
																'b74: {
																	v301 = any(&v298);
																	if v301 {
																		v306 = clt_r(v299, v66);
																		v307 = and_r(v298, v306);
																		v308 = any(&v307);
																		if v308 {
																			'b86: {
																				v315 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v299), R([vdupq_n_u32(0); 1]))), v307);
																				v316 = v315;
																				v319 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v299.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v325 = orr_r(v319, ne64(and_r(shrv64(v243, and_r(lo::<1, 2>(cat_w(v315, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v326 = and_r(v307, v325);
																				v327 = bic_r(v307, v326);
																				v328 = bic_r(v327, v208);
																				v329 = any(&v328);
																				if v329 {
																					'b92: {
																						v332 = v256;
																						v333 = and_r(v328, v332);
																						v334 = any(&v333);
																						if v334 {
																							v341 = i9219595984fa69d7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v333, a0, a1, v316, v243);
																							v343 = bsl_r(v333, ceq_r(v341, R([vdupq_n_u32(0); 1])), v256);
																							v346 = v343;
																							break 'b92;
																						} else {
																							v346 = v256;
																							break 'b92;
																						}
																					}
																					v347 = v346;
																					v348 = and_r(v328, v347);
																					v349 = orr_r(v326, v348);
																					v350 = bic_r(v328, v349);
																					v351 = bic_r(v350, v208);
																					v352 = any(&v351);
																					if v352 {
																						v354 = fla(cx.fp as u64 + 13824, 4);
																						v355 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v351, a0, a1, v316, v243, v354);
																						v357 = cne_r(v355, splat(0u32 as u32));
																						v358 = and_r(v351, v357);
																						v359 = bsl_r(v358, splat(if true { u32::MAX } else { 0 }), v300);
																						v337 = v359;
																						break 'b86;
																					} else {
																						v337 = v300;
																						break 'b86;
																					}
																				} else {
																					v337 = v300;
																					break 'b86;
																				}
																			}
																			v338 = bic_r(v307, v208);
																			v339 = any(&v338);
																			if v339 {
																				v363 = bsl_r(v338, add_r(v299, splat(1u32 as u32)), v299);
																				(v298, v299, v300) = (v338, v363, v337);
																				continue 'l60;
																			} else {
																				v303 = v337;
																				break 'b74;
																			}
																		} else {
																			v303 = v300;
																			break 'b74;
																		}
																	} else {
																		v303 = v300;
																		break 'b74;
																	}
																}
																if v233 {
																	(v368, v369, v370, v371) = (v232, splat(0u32 as u32), v208, v209);
																	'l87: loop {
																		v372 = any(&v368);
																		if v372 {
																			v375 = clt_r(v369, v66);
																			v376 = and_r(v368, v375);
																			v377 = any(&v376);
																			if v377 {
																				'b110: {
																					v384 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v369), R([vdupq_n_u32(0); 1]))), v376);
																					v385 = v384;
																					v388 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v369.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v389 = cat_w(v384, R([vdupq_n_u32(0); 1]));
																					v394 = orr_r(v388, ne64(and_r(shrv64(v243, and_r(lo::<1, 2>(v389), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v395 = and_r(v376, v394);
																					v396 = bic_r(v376, v395);
																					v397 = bic_r(v396, v370);
																					v398 = any(&v397);
																					if v398 {
																						'b113: {
																							v401 = v256;
																							v402 = and_r(v397, v401);
																							v403 = any(&v402);
																							if v403 {
																								v411 = i9219595984fa69d7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v402, a0, a1, v385, v243);
																								v413 = bsl_r(v402, ceq_r(v411, R([vdupq_n_u32(0); 1])), v256);
																								v416 = v413;
																								break 'b113;
																							} else {
																								v416 = v256;
																								break 'b113;
																							}
																						}
																						v417 = v416;
																						v418 = and_r(v397, v417);
																						v419 = orr_r(v395, v418);
																						v420 = bic_r(v397, v419);
																						v421 = bic_r(v420, v370);
																						v422 = any(&v421);
																						if v422 {
																							'b124: {
																								v424 = v303;
																								v425 = and_r(v421, v424);
																								v426 = any(&v425);
																								if v426 {
																									v429 = fla(cx.fp as u64 + 13824, 4);
																									v430 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v425, a0, a1, v385, v243, v429);
																									v432 = bsl_r(v425, ceq_r(v430, splat(0u32 as u32)), v303);
																									v435 = v432;
																									break 'b124;
																								} else {
																									v435 = v303;
																									break 'b124;
																								}
																							}
																							v436 = v435;
																							v437 = and_r(v421, v436);
																							v438 = orr_r(v419, v437);
																							v439 = bic_r(v421, v438);
																							v440 = bic_r(v439, v370);
																							v441 = any(&v440);
																							if v441 {
																								'b129: {
																									v443 = fla(cx.fp as u64 + 14080, 48);
																									v444 = fla(cx.fp as u64 + 15616, 48);
																									v445 = (l64(a0)[first(&v440)] as u64);
																									v447 = eq64(a0, splat64(v445 as u64));
																									v448 = bic_r(v440, v447);
																									v449 = (l64(a1)[first(&v440)] as u64);
																									v451 = eq64(a1, splat64(v449 as u64));
																									v452 = bic_r(v440, v451);
																									v453 = orr_r(v448, v452);
																									v454 = any(&v453);
																									if v454 {
																										i9fd042d7d6ba9bf6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, a0, a1, v385, v243);
																										v458 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v440, 48);
																										break 'b129;
																									} else {
																										ia8591ffb4c0d9920(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v445, v449, v385, v243);
																										v462 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v440, 48);
																										break 'b129;
																									}
																								}
																								cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v440, 48);
																								v466 = fla(cx.fp as u64 + 14124, 48);
																								v467 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																								v469 = ceq_r(v467, splat(0u32 as u32));
																								v470 = and_r(v440, v469);
																								v471 = bsl_r(v470, splat(if false { u32::MAX } else { 0 }), v371);
																								v472 = orr_r(v370, v470);
																								v473 = bic_r(v440, v438);
																								v474 = bic_r(v473, v472);
																								v475 = any(&v474);
																								if v475 {
																									'b134: {
																										v477 = fla(cx.fp as u64 + 17152, 8);
																										v478 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v474, v443, v227, v239);
																										{ let i = words1(iota(0)); stj_u64(v474, v478, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																										v480 = fla(cx.fp as u64 + 17408, 8);
																										v481 = fla(cx.fp as u64 + 14088, 48);
																										v482 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																										v483 = ge64(splat64(4294967295u64 as u64), v239);
																										v486 = and_r(v483, ge64(splat64(4294967295u64 as u64), v482));
																										v487 = and_r(v474, v486);
																										v489 = shr64(mul64(v239, v482), (16u64 as u32) % 64);
																										v490 = bic_r(v474, v438);
																										v491 = bic_r(v490, v487);
																										v492 = any(&v491);
																										if v492 {
																											v496 = ge64(v239, v482);
																											v497 = bic_r(v491, v496);
																											v498 = bsl_w(v497, v482, v239);
																											v499 = bsl_w(v497, v239, v482);
																											v501 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v491, shr64(v498, (16u64 as u32) % 64), v499);
																											v502 = bsl_w(v491, v501, v489);
																											v505 = v502;
																											break 'b134;
																										} else {
																											v505 = v489;
																											break 'b134;
																										}
																									}
																									{ let i = words1(iota(0)); stj_u64(v474, v505, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v507 = fla(cx.fp as u64 + 17664, 8);
																									{ let i = words1(iota(0)); stj_u64(v474, orr_r(v243, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v389), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v511 = iccbca47b3525806d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v474, a0, a1, v507, v477, v480);
																									v513 = ceq_r(v511, R([vdupq_n_u32(0); 1]));
																									v514 = and_r(v474, v513);
																									v515 = bsl_r(v514, splat(if false { u32::MAX } else { 0 }), v471);
																									v516 = orr_r(v472, v514);
																									v517 = bic_r(v490, v516);
																									v518 = any(&v517);
																									if v518 {
																										v520 = ld64n((cx.fp as u64 + 17664) as u64);
																										v521 = ib7b20f6475d83591(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v517, a3, a4, v66, v520);
																										v523 = add_r(a4, mul_r(splat(24u32 as u32), v521));
																										v524 = ld64n((cx.fp as u64 + 17152) as u64);
																										v526 = add64(a3, cat_w(v523, R([vdupq_n_u32(0); 1])));
																										v527 = lda_u64(v526, v517);
																										v529 = lt64(v524, v527);
																										v530 = and_r(v517, v529);
																										v531 = any(&v530);
																										if v531 {
																											v534 = ld64n((cx.fp as u64 + 17152) as u64);
																											sta_u64(v526, v530, v534);
																											v538 = add64(a3, cat_w(add_r(v523, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v539 = ld64n((cx.fp as u64 + 17408) as u64);
																											sta_u64(v538, v530, v539);
																											v543 = add64(a3, cat_w(add_r(v523, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v544 = ld64n((cx.fp as u64 + 17664) as u64);
																											sta_u64(v543, v530, v544);
																											v549 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v521)), R([vdupq_n_u32(0); 1])));
																											sta_u32(v549, v530, orr_r(v207, R(core::array::from_fn(|r| vshlq_u32(v369.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																											(v406, v407) = (v516, v515);
																											break 'b110;
																										} else {
																											(v406, v407) = (v516, v515);
																											break 'b110;
																										}
																									} else {
																										(v406, v407) = (v516, v515);
																										break 'b110;
																									}
																								} else {
																									(v406, v407) = (v472, v471);
																									break 'b110;
																								}
																							} else {
																								(v406, v407) = (v370, v371);
																								break 'b110;
																							}
																						} else {
																							(v406, v407) = (v370, v371);
																							break 'b110;
																						}
																					} else {
																						(v406, v407) = (v370, v371);
																						break 'b110;
																					}
																				}
																				v408 = bic_r(v376, v406);
																				v409 = any(&v408);
																				if v409 {
																					v556 = bsl_r(v408, add_r(v369, splat(1u32 as u32)), v369);
																					(v368, v369, v370, v371) = (v408, v556, v406, v407);
																					continue 'l87;
																				} else {
																					(v246, v247) = (v406, v407);
																					break 'b45;
																				}
																			} else {
																				(v246, v247) = (v370, v371);
																				break 'b45;
																			}
																		} else {
																			(v246, v247) = (v370, v371);
																			break 'b45;
																		}
																	}
																} else {
																	(v246, v247) = (v208, v209);
																	break 'b45;
																}
															}
														}
													} else {
														(v246, v247) = (v208, v209);
														break 'b45;
													}
												}
												v248 = bic_r(v219, v246);
												v249 = any(&v248);
												if v249 {
													v560 = bsl_r(v248, add_r(v207, splat(1u32 as u32)), v207);
													(v206, v207, v208, v209) = (v248, v560, v246, v247);
													continue 'l34;
												} else {
													(v212, v213) = (v246, v247);
													break 'b39;
												}
											} else {
												(v212, v213) = (v208, v209);
												break 'b39;
											}
										} else {
											(v212, v213) = (v208, v209);
											break 'b39;
										}
									}
									v214 = bic_r(v158, v212);
									v215 = any(&v214);
									if v215 {
										v563 = sub_r(v139, splat(1u32 as u32));
										v568 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v563)), R([vdupq_n_u32(0); 1]))), v214);
										v570 = eq64(v568, splat64(18446744073709551615u64 as u64));
										v571 = and_r(v214, v570);
										v572 = bsl_r(v571, splat(if false { u32::MAX } else { 0 }), v213);
										v573 = orr_r(v212, v571);
										v574 = bic_r(v214, v573);
										v575 = any(&v574);
										if v575 {
											(v580, v581, v582) = (v574, v563, splat(0u32 as u32));
											'l52: loop {
												'b63: {
													v583 = any(&v580);
													if v583 {
														v590 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v581)), R([vdupq_n_u32(0); 1])));
														v591 = lda_u32(v590, v580);
														v593 = cne_r(v591, splat(4294967295u32 as u32));
														v594 = and_r(v580, v593);
														v595 = any(&v594);
														if v595 {
															v599 = bsl_r(v594, add_r(v582, splat(1u32 as u32)), v582);
															v600 = bic_r(v594, v573);
															v601 = any(&v600);
															if v601 {
																v604 = lda_u32(v590, v600);
																v606 = bsl_r(v600, and_r(v604, splat(65535u32 as u32)), v581);
																(v580, v581, v582) = (v600, v606, v599);
																continue 'l52;
															} else {
																v585 = v599;
																break 'b63;
															}
														} else {
															v585 = v582;
															break 'b63;
														}
													} else {
														v585 = v582;
														break 'b63;
													}
												}
												(v609, v610, v611, v612) = (v574, v563, v585, splat64(0u64 as u64));
												'l69: loop {
													'b83: {
														v613 = any(&v609);
														if v613 {
															v620 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v610)), R([vdupq_n_u32(0); 1])));
															v621 = lda_u32(v620, v609);
															v623 = cne_r(v621, splat(4294967295u32 as u32));
															v624 = and_r(v609, v623);
															v625 = any(&v624);
															if v625 {
																v628 = add_r(a4, splat(114688u32 as u32));
																v629 = lda_u32(v620, v624);
																v634 = lda_u8(add64(a3, cat_w(add_r(v628, R(core::array::from_fn(|r| vshlq_u32(v629.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v624);
																v636 = bsl_r(v624, sub_r(v611, splat(1u32 as u32)), v611);
																v638 = lda_u32(add64(a1, splat64(56u64 as u64)), v624);
																sta_u8(add64(a5, cat_w(add_r(add_r(v638, splat(24u32 as u32)), v636), R([vdupq_n_u32(0); 1]))), v624, v634);
																v647 = bsl_w(v624, orr_r(v612, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v634, R([vdupq_n_u32(0); 1]))), splat(63)))), v612);
																v648 = bic_r(v624, v573);
																v649 = any(&v648);
																if v649 {
																	v652 = lda_u32(v620, v648);
																	v654 = bsl_r(v648, and_r(v652, splat(65535u32 as u32)), v610);
																	(v609, v610, v611, v612) = (v648, v654, v636, v647);
																	continue 'l69;
																} else {
																	v615 = v647;
																	break 'b83;
																}
															} else {
																v615 = v612;
																break 'b83;
															}
														} else {
															v615 = v612;
															break 'b83;
														}
													}
													'b98: {
														if v575 {
															(v657, v658) = (0u32, v585);
															'l97: loop {
																'b107: {
																	v659 = (v657 as u64);
																	v663 = eq64(and_r(shr64(v615, (v659 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v664 = and_r(v574, v663);
																	v665 = any(&v664);
																	if v665 {
																		v672 = lda_u32(add64(a1, splat64(56u64 as u64)), v664);
																		v676 = add64(a5, cat_w(add_r(add_r(v672, splat(24u32 as u32)), v658), R([vdupq_n_u32(0); 1])));
																		sta_u8(v676, v664, splat(((v657 as u8)) as u32));
																		v680 = bsl_r(v664, add_r(v658, splat(1u32 as u32)), v658);
																		v683 = v680;
																		break 'b107;
																	} else {
																		v683 = v658;
																		break 'b107;
																	}
																}
																if v575 {
																	v685 = v657.wrapping_add(1u32);
																	if v575 {
																		if ((v685 < 64u32)) {
																			(v657, v658) = (v685, v683);
																			continue 'l97;
																		} else {
																			break 'b98;
																		}
																	} else {
																		break 'b98;
																	}
																} else {
																	break 'b98;
																}
															}
														} else {
															break 'b98;
														}
													}
													v667 = bsl_r(v574, splat(if true { u32::MAX } else { 0 }), v572);
													v56 = v667;
													break 'b4;
												}
											}
										} else {
											v56 = v572;
											break 'b4;
										}
									} else {
										v56 = v213;
										break 'b4;
									}
								}
							} else {
								v56 = v156;
								break 'b4;
							}
						}
					} else {
						v56 = v133;
						break 'b4;
					}
				} else {
					v56 = v67;
					break 'b4;
				}
			}
		} else {
			v54 = i745bdbb62da7f575(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v32, v36, a2, v41, a4, v46);
			v56 = v54;
			break 'b4;
		}
	}
	return v56;
}

/// `merge_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fa4ab6a3f853ee7(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i2f47fce5301bb2ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6facfd13f9e838c4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v43: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v99: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v45: R<1>;
	let mut v105: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v94: R<1>;
	let mut v119: u64;
	let mut v120: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v132: bool;
	let mut v90: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v134: R<1>;
	let mut v183: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v177: R<1>;
	let mut v206: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v173: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v224: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v226: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v246: R<2>;
	let mut v248: R<1>;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	(v21, v22, v23, v24) = (v3, splat(0u32 as u32), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v25 = any(&v21);
			if v25 {
				v33 = clt_r(v22, a5);
				v34 = and_r(v21, v33);
				v35 = any(&v34);
				if v35 {
					(v40, v41, v42) = (v34, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b16: {
							v43 = any(&v40);
							if v43 {
								v55 = clt_r(v41, splat(4u32 as u32));
								v56 = and_r(v40, v55);
								v57 = any(&v56);
								if v57 {
									'b26: {
										v60 = v42;
										v61 = and_r(v56, v60);
										v62 = any(&v61);
										if v62 {
											v66 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v22));
											v67 = mul_r(splat(8u32 as u32), v41);
											v68 = add_r(v66, v67);
											v71 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v68), 1);
											v72 = v71;
											v75 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v67);
											v78 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v75), 1);
											v81 = bsl_r(v61, eq64(v72, v78), v42);
											v84 = v81;
											break 'b26;
										} else {
											v84 = v42;
											break 'b26;
										}
									}
									v85 = bsl_r(v56, v84, v42);
									v86 = bic_r(v56, v23);
									v87 = any(&v86);
									if v87 {
										v90 = bsl_r(v86, add_r(v41, splat(1u32 as u32)), v41);
										(v40, v41, v42) = (v86, v90, v85);
										continue 'l7;
									} else {
										v45 = v85;
										break 'b16;
									}
								} else {
									v45 = v42;
									break 'b16;
								}
							} else {
								v45 = v42;
								break 'b16;
							}
						}
						v46 = bic_r(v34, v23);
						v47 = v45;
						v48 = and_r(v46, v47);
						v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v24);
						v50 = orr_r(v23, v48);
						v51 = bic_r(v34, v50);
						v52 = any(&v51);
						if v52 {
							v94 = bsl_r(v51, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23, v24) = (v51, v94, v50, v49);
							continue 'l1;
						} else {
							(v27, v28) = (v50, v49);
							break 'b6;
						}
					}
				} else {
					(v27, v28) = (v23, v24);
					break 'b6;
				}
			} else {
				(v27, v28) = (v23, v24);
				break 'b6;
			}
		}
		'b13: {
			v29 = bic_r(v3, v27);
			v30 = any(&v29);
			if v30 {
				(v101, v102, v103, v104) = (v29, splat(0u32 as u32), v27, v28);
				'l12: loop {
					'b25: {
						v105 = any(&v101);
						if v105 {
							v113 = clt_r(v102, a3);
							v114 = and_r(v101, v113);
							v115 = any(&v114);
							if v115 {
								v119 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v120 = mul_r(splat(4u32 as u32), v102);
								v125 = ld_u32((0u64.wrapping_add((v119 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v114, v120), 1);
								v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v125.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v129, v130, v131) = (v114, splat(0u32 as u32), v126);
								'l27: loop {
									'b38: {
										v132 = any(&v129);
										if v132 {
											v144 = clt_r(v130, splat(4u32 as u32));
											v145 = and_r(v129, v144);
											v146 = any(&v145);
											if v146 {
												'b46: {
													v149 = v131;
													v150 = and_r(v145, v149);
													v151 = any(&v150);
													if v151 {
														v154 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, splat64(a2 as u64), v102, v130);
														v156 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v158 = add_r(v156, mul_r(splat(8u32 as u32), v130));
														v161 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v150, v158), 1);
														v164 = bsl_r(v150, eq64(v154, v161), v131);
														v167 = v164;
														break 'b46;
													} else {
														v167 = v131;
														break 'b46;
													}
												}
												v168 = bsl_r(v145, v167, v131);
												v169 = bic_r(v145, v103);
												v170 = any(&v169);
												if v170 {
													v173 = bsl_r(v169, add_r(v130, splat(1u32 as u32)), v130);
													(v129, v130, v131) = (v169, v173, v168);
													continue 'l27;
												} else {
													v134 = v168;
													break 'b38;
												}
											} else {
												v134 = v131;
												break 'b38;
											}
										} else {
											v134 = v131;
											break 'b38;
										}
									}
									v135 = bic_r(v114, v103);
									v136 = v134;
									v137 = and_r(v135, v136);
									v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v104);
									v139 = orr_r(v103, v137);
									v140 = bic_r(v114, v139);
									v141 = any(&v140);
									if v141 {
										v177 = bsl_r(v140, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103, v104) = (v140, v177, v139, v138);
										continue 'l12;
									} else {
										(v107, v108) = (v139, v138);
										break 'b25;
									}
								}
							} else {
								(v107, v108) = (v103, v104);
								break 'b25;
							}
						} else {
							(v107, v108) = (v103, v104);
							break 'b25;
						}
					}
					v109 = bic_r(v29, v107);
					v110 = any(&v109);
					if v110 {
						if ((a4 == 4294967295u32)) {
							v183 = bsl_r(v109, splat(if true { u32::MAX } else { 0 }), v108);
							v99 = v183;
							break 'b13;
						} else {
							if v110 {
								v186 = fla(cx.fp as u64 + 6912, 368);
								v188 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v189 = add_r(v188, splat(0u32 as u32));
								v192 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v109, v189), 1);
								v193 = v192;
								v194 = fla(cx.fp as u64 + 18688, 368);
								i21044f4f82631d4c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, a0, a4, 0u32, v193);
								v196 = fla(cx.fp as u64 + 61952, 368);
								cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 61952), iota(0), 368), &v109, 368);
								cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v109, 368);
								v199 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, v186);
								(v202, v203, v204, v205) = (v109, v199, v107, v108);
								'l45: loop {
									'b53: {
										v206 = any(&v202);
										if v206 {
											v214 = cne_r(v203, splat(4294967295u32 as u32));
											v215 = and_r(v202, v214);
											v216 = any(&v215);
											if v216 {
												(v221, v222, v223) = (v215, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l54: loop {
													'b59: {
														v224 = any(&v221);
														if v224 {
															v236 = clt_r(v222, splat(4u32 as u32));
															v237 = and_r(v221, v236);
															v238 = any(&v237);
															if v238 {
																'b64: {
																	v241 = v223;
																	v242 = and_r(v237, v241);
																	v243 = any(&v242);
																	if v243 {
																		v246 = i64148e5bb506cdd7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, a0, a4, v203, v222);
																		v248 = add_r(v188, mul_r(splat(8u32 as u32), v222));
																		v251 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v248), 1);
																		v254 = bsl_r(v242, eq64(v246, v251), v223);
																		v257 = v254;
																		break 'b64;
																	} else {
																		v257 = v223;
																		break 'b64;
																	}
																}
																v258 = bsl_r(v237, v257, v223);
																v259 = bic_r(v237, v204);
																v260 = any(&v259);
																if v260 {
																	v263 = bsl_r(v259, add_r(v222, splat(1u32 as u32)), v222);
																	(v221, v222, v223) = (v259, v263, v258);
																	continue 'l54;
																} else {
																	v226 = v258;
																	break 'b59;
																}
															} else {
																v226 = v223;
																break 'b59;
															}
														} else {
															v226 = v223;
															break 'b59;
														}
													}
													v227 = bic_r(v215, v204);
													v228 = v226;
													v229 = and_r(v227, v228);
													v230 = bsl_r(v229, splat(if false { u32::MAX } else { 0 }), v205);
													v231 = orr_r(v204, v229);
													v232 = bic_r(v215, v231);
													v233 = any(&v232);
													if v233 {
														v266 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, v186);
														v267 = bsl_r(v232, v266, v203);
														(v202, v203, v204, v205) = (v232, v267, v231, v230);
														continue 'l45;
													} else {
														(v208, v209) = (v231, v230);
														break 'b53;
													}
												}
											} else {
												(v208, v209) = (v204, v205);
												break 'b53;
											}
										} else {
											(v208, v209) = (v204, v205);
											break 'b53;
										}
									}
									v210 = bic_r(v109, v208);
									v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v209);
									v99 = v211;
									break 'b13;
								}
							} else {
								v99 = v108;
								break 'b13;
							}
						}
					} else {
						v99 = v108;
						break 'b13;
					}
				}
			} else {
				v99 = v28;
				break 'b13;
			}
		}
		return v99;
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7008615afab438f1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v82: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v114: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v13 = fla(cx.fp as u64 + 7680, 80);
		v15 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v16 = fla(cx.fp as u64 + 10240, 80);
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v15);
			v24 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		} else {
			if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v17, v15);
			v28 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v33, v34, v35, v36) = (v2, a1, splat(0u32 as u32), v8);
	'l4: loop {
		'b9: {
			v37 = fla(cx.fp as u64 + 7728, 80);
			v38 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v39 = fla(cx.fp as u64 + 7724, 80);
			v40 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v41 = sub_r(v38, v40);
			v42 = i7cef173fa23c53a4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v33, v13);
			v43 = add_r(v41, v42);
			v44 = clt_r(v34, v43);
			v45 = v44;
			v46 = bic_r(v33, v45);
			v47 = add_r(v35, splat(1u32 as u32));
			v49 = lda_u32(add64(a0, splat64(204u64 as u64)), v46);
			v52 = orr_r(v44, ceq_r(v47, v49));
			v53 = and_r(v33, v52);
			v54 = any(&v53);
			if v54 {
				'b10: {
					sta_u8(a3, v53, and_r(cge_r(v34, v41), splat(1)));
					v58 = cne_r(lda_u8(a3, v53), R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = and_r(v53, v59);
					v61 = bic_r(v53, v59);
					v62 = any(&v60);
					if v62 {
						v69 = fla(cx.fp as u64 + 7696, 80);
						v70 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v71 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v60);
						v76 = i13534b90398b1d89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v70, 0u32, sub_r(add_r(v73, v34), v41), splat(1u32 as u32), 0u64);
						v78 = lo::<1, 2>(v76);
						v81 = v78;
						break 'b10;
					} else {
						v81 = splat(v12 as u32);
						break 'b10;
					}
				}
				v82 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
				sta_u32(a2, v53, bsl_r(v61, add_r(v82, v34), v81));
				v86 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v53, 80);
				v88 = orr_r(v36, v53);
				v65 = v88;
				break 'b9;
			} else {
				v65 = v36;
				break 'b9;
			}
		}
		'b15: {
			v66 = bic_r(v33, v65);
			v67 = any(&v66);
			if v67 {
				'b16: {
					v91 = bsl_r(v66, sub_r(v34, v43), v34);
					v92 = fla(cx.fp as u64 + 7732, 80);
					v93 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
					v94 = fla(cx.fp as u64 + 13568, 80);
					v95 = (l64(a0)[first(&v66)] as u64);
					v97 = eq64(a0, splat64(v95 as u64));
					v98 = bic_r(v66, v97);
					v99 = any(&v98);
					if v99 {
						i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v66, a0, v93);
						v105 = fla(cx.fp as u64 + 27648, 80);
						cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v66, 80);
						break 'b16;
					} else {
						if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v66, v95, v93);
						v109 = fla(cx.fp as u64 + 27648, 80);
						cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v66, 80);
						break 'b16;
					}
				}
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v66, 80);
				v102 = v91;
				break 'b15;
			} else {
				v102 = v34;
				break 'b15;
			}
		}
		if v67 {
			v114 = bsl_r(v66, v47, v35);
			if v67 {
				(v33, v34, v35, v36) = (v66, v102, v114, v65);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70153ad00f8a5038(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = i82022102b685ec15(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i5e584e0ab1e5a344(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7038fbc3bbbf652b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7053fc5bdc1def22(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v175: R<1>;
	let mut v178: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v22 = (((a1 as u64)) as *const u64).read_unaligned();
	v24 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v25 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v25 as u64) as *mut u8, 480); }
	v27 = (cx.fp as u64 + 3804);
	v28 = (((v27 as u64)) as *const u32).read_unaligned();
	v29 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(splat(v28 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v30 = (((v27 as u64)) as *const u32).read_unaligned();
	v31 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(splat(v30 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v32 = (((v25 as u64)) as *const u32).read_unaligned();
	v34 = cge_r(v29, splat(v32 as u32));
	v35 = and_r(v3, v34);
	v36 = bic_r(v3, v35);
	v37 = any(&v36);
	if v37 {
		v39 = i6c5cb54ebb77cc1d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v36, a0, v25, v29);
		v40 = fla(cx.fp as u64 + 22784, 480);
		cpy(at((cx.fp as u64 + 22784), iota(0), 480), [(v25 as u64); 8], &v36, 480);
		v42 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v36, splat64(a0 as u64), v40, v29);
		v43 = add_r(v42, splat(4u32 as u32));
		v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v36, v43), 1);
		v48 = cne_r(v46, splat(0u32 as u32));
		v49 = and_r(v36, v48);
		v50 = orr_r(v35, v49);
		v51 = bic_r(v36, v50);
		v52 = any(&v51);
		if v52 {
			v56 = add_r(a3, mul_r(splat(4u32 as u32), a4));
			v59 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v51, v56), 1);
			v61 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), v59));
			v64 = ld_u64((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v51, v61), 1);
			v65 = add_r(v39, splat(32u32 as u32));
			v66 = (!3u32);
			v68 = cat_w(and_r(v65, splat(v66 as u32)), R([vdupq_n_u32(0); 1]));
			v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v51, v65), 1);
			v75 = lo::<1, 2>(add64(v68, mul64(sx64(v71), splat64((4i64 as i64) as u64))));
			v76 = lo::<1, 2>(v64);
			v77 = (cx.fp as u64 + 3812);
			v78 = (((v77 as u64)) as *const u32).read_unaligned();
			v82 = add_r(v75, mul_r(splat(4u32 as u32), and_r(v76, splat(v78.wrapping_sub(1u32) as u32))));
			v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v51, v82), 1);
			v87 = lo::<1, 2>(shr64(v64, (32u64 as u32) % 64));
			v88 = (!1u32);
			v89 = and_r(v87, splat(v88 as u32));
			(v92, v93, v94) = (v51, v31, v9);
			'l5: loop {
				v95 = any(&v92);
				if v95 {
					v97 = cgt_r(v93, v85);
					v101 = and_r(v97, cgt_r(add_r(v93, splat(8u32 as u32)), v31));
					v102 = and_r(v92, v101);
					v103 = any(&v102);
					if v103 {
						'b14: {
							v106 = (((v27 as u64)) as *const u32).read_unaligned();
							v111 = add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v29, splat(v106 as u32)), v93), splat(1u32 as u32))));
							v114 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v102, v111), 1);
							v116 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), v114));
							v119 = ld_u64((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v102, v116), 1);
							v124 = cne_r(and_r((lo::<1, 2>(shr64(v119, (32u64 as u32) % 64))), splat(v88 as u32)), v89);
							v125 = and_r(v102, v124);
							v126 = bic_r(v102, v94);
							v127 = bic_r(v126, v125);
							v128 = bic_r(v127, v50);
							v129 = any(&v128);
							if v129 {
								'b15: {
									v132 = v25.wrapping_add(232u64);
									v133 = (((v27 as u64)) as *const u32).read_unaligned();
									v134 = bsl_r(v128, { let w0 = words1(v114); let w1 = words1(splat(v133 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v135 = (((v27 as u64)) as *const u32).read_unaligned();
									v136 = bsl_r(v128, { let w0 = words1(v59); let w1 = words1(splat(v135 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v137 = v25.wrapping_add(56u64);
									v138 = cat_w(v29, R([vdupq_n_u32(0); 1]));
									v140 = add64(splat64(v137 as u64), mul64(v138, splat64(32u64 as u64)));
									v141 = v25.wrapping_add(16u64);
									v144 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v128, v29), 4);
									v145 = if19b9c237756a497(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v128, splat64(v132 as u64), v134, v136, v140, v144);
									v146 = v145;
									v147 = and_r(v128, v146);
									v148 = any(&v147);
									if v148 {
										v156 = add_r(v39, splat(48u32 as u32));
										v158 = cat_w(and_r(v156, splat(v66 as u32)), R([vdupq_n_u32(0); 1]));
										v161 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v147, v156), 1);
										v165 = lo::<1, 2>(add64(v158, mul64(sx64(v161), splat64((4i64 as i64) as u64))));
										v167 = add_r(v165, mul_r(splat(4u32 as u32), v31));
										v169 = add64(splat64(a0 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
										v170 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v147, v167), 1);
										{ let i = words1(v167); stj_u32(v147, orr_r(v170, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v175 = orr_r(v94, v128);
								v151 = v175;
								break 'b14;
							} else {
								v151 = v94;
								break 'b14;
							}
						}
						v152 = bic_r(v102, v151);
						v153 = bic_r(v152, v50);
						v154 = any(&v153);
						if v154 {
							v178 = bsl_r(v153, sub_r(v93, splat(1u32 as u32)), v93);
							(v92, v93, v94) = (v153, v178, v151);
							continue 'l5;
						} else {
							return ;
						}
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70e6e19864592100(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i64a99c976fbfd86a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70f3f7f76e219baf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = if786ae1ddacda9ed(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, add_r(splat(v20 as u32), a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i1f9ad0ddd68f5a41(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
				v45 = ie551b4236eed92d2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v26, v24);
				v46 = if786ae1ddacda9ed(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v44, v45);
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i1f9ad0ddd68f5a41(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
					v42 = v51;
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v58 = add_r(splat(v30 as u32), mul_r(splat(8u32 as u32), add_r(splat(v24.wrapping_mul(v32) as u32), a2)));
						v61 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v58), 1);
						v42 = v61;
						break 'b3;
					} else {
						v67 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), add_r(splat(v24.wrapping_mul(v32.wrapping_add(1u32)) as u32), a2)));
						v70 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v67), 1);
						v71 = cat_w(v70, R([vdupq_n_u32(0); 1]));
						v42 = v71;
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `refs_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i713a071ac48836e8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v109 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i253287539c78d997(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 30u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i715e15ce7201b5c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71a6f509561ce9d5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = if108233f615889f6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i4900813418efc23f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

