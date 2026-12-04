//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1085fb7936ecdb2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: i64;
	let mut v100: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v91: R<1>;
	let mut v133: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v135: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v203: bool;
	let mut v160: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v205: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v232: R<1>;
	let mut v239: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v246: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v254: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v195: R<1>;
	let mut v269: R<1>;
	'b5: {
		v8 = k;
		v20 = (l64(a0)[first(&v8)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v8, v22);
		v24 = (l64(a1)[first(&v8)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a1, splat64(48u64 as u64));
			v32 = lda_u32(v31, v8);
			v33 = add64(a1, splat64(44u64 as u64));
			v34 = lda_u32(v33, v8);
			v36 = ceq_r(v32, v34);
			v37 = and_r(v8, v36);
			v38 = bic_r(v8, v37);
			v39 = any(&v38);
			if v39 {
				'b9: {
					v45 = lda_u64(a1, v38);
					v47 = lda_u32(add64(v45, splat64(36u64 as u64)), v38);
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v38, v49);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(v33, v50);
						(v62, v63, v64, v65) = (v50, v54, splat(4294967295u32 as u32), v37);
						'l8: loop {
							'b16: {
								v66 = any(&v62);
								if v66 {
									v74 = lda_u32(v31, v62);
									v76 = clt_r(v63, v74);
									v77 = and_r(v62, v76);
									v78 = any(&v77);
									if v78 {
										v81 = i1baa779add20618c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v77, a0, a1, v63, a2);
										v82 = v81;
										v83 = and_r(v77, v82);
										v84 = bsl_r(v83, v63, v64);
										v85 = orr_r(v65, v83);
										v86 = bic_r(v77, v85);
										v87 = any(&v86);
										if v87 {
											v91 = bsl_r(v86, add_r(v63, splat(1u32 as u32)), v63);
											(v62, v63, v64, v65) = (v86, v91, v84, v85);
											continue 'l8;
										} else {
											(v68, v69) = (v85, v84);
											break 'b16;
										}
									} else {
										(v68, v69) = (v65, v64);
										break 'b16;
									}
								} else {
									(v68, v69) = (v65, v64);
									break 'b16;
								}
							}
							v70 = bic_r(v50, v68);
							v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
							v72 = orr_r(v68, v70);
							(v57, v58) = (v72, v71);
							break 'b9;
						}
					} else {
						(v57, v58) = (v37, splat(4294967295u32 as u32));
						break 'b9;
					}
				}
				v59 = bic_r(v38, v57);
				v60 = any(&v59);
				if v60 {
					'b22: {
						v94 = lda_u64(a1, v59);
						v95 = lda_u64(a1, v59);
						v98 = (((112u32 & ((!7u32)))) as i64);
						v100 = lda_u32(add64(v95, splat64(112u64 as u64)), v59);
						v106 = add64(v94, cat_w((lo::<1, 2>(add64(splat64(v98 as u64), mul64(sx64(v100), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v108 = lda_u32(add64(v106, splat64(0u64 as u64)), v59);
						v110 = lda_u32(add64(v106, splat64(4u64 as u64)), v59);
						v112 = cne_r(v110, splat(0u32 as u32));
						v113 = and_r(v59, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u16(add64(v106, splat64(8u64 as u64)), v113);
							v119 = v118;
							v120 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v113, a0, a2, v119);
							v121 = lda_u32(v33, v113);
							v122 = lda_u32(v31, v113);
							(v130, v131, v132) = (v113, v121, v122);
							'l21: loop {
								'b29: {
									v133 = any(&v130);
									if v133 {
										v138 = clt_r(v131, v132);
										v139 = and_r(v130, v138);
										v140 = any(&v139);
										if v140 {
											v144 = R(core::array::from_fn(|r| vshlq_u32(add_r(v131, v132).0[r], vdupq_n_s32(-1))));
											v145 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v139, a1, v144, v119);
											v147 = lt64s(v145, v120);
											v148 = and_r(v139, v147);
											v149 = bic_r(v139, v147);
											v151 = bsl_r(v148, add_r(v144, splat(1u32 as u32)), v131);
											v152 = bsl_r(v149, v144, v132);
											v153 = bic_r(v139, v57);
											(v130, v131, v132) = (v153, v151, v152);
											continue 'l21;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v135 = bic_r(v113, v57);
								(v156, v157, v158, v159) = (v135, v131, v58, v57);
								'l31: loop {
									'b41: {
										v160 = any(&v156);
										if v160 {
											'b45: {
												v168 = lda_u32(v31, v156);
												v169 = clt_r(v157, v168);
												v170 = v169;
												v171 = and_r(v156, v170);
												v172 = any(&v171);
												if v172 {
													v175 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v171, a1, v157, v119);
													v177 = bsl_r(v171, eq64(v175, v120), v169);
													v180 = v177;
													break 'b45;
												} else {
													v180 = v169;
													break 'b45;
												}
											}
											v181 = v180;
											v182 = and_r(v156, v181);
											v183 = any(&v182);
											if v183 {
												v185 = i1baa779add20618c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v182, a0, a1, v157, a2);
												v186 = v185;
												v187 = and_r(v182, v186);
												v188 = bsl_r(v187, v157, v158);
												v189 = orr_r(v159, v187);
												v190 = bic_r(v182, v189);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_r(v190, add_r(v157, splat(1u32 as u32)), v157);
													(v156, v157, v158, v159) = (v190, v195, v188, v189);
													continue 'l31;
												} else {
													(v162, v163) = (v189, v188);
													break 'b41;
												}
											} else {
												(v162, v163) = (v159, v158);
												break 'b41;
											}
										} else {
											(v162, v163) = (v159, v158);
											break 'b41;
										}
									}
									v164 = bic_r(v135, v162);
									v165 = bsl_r(v164, splat(4294967295u32 as u32), v163);
									v166 = orr_r(v162, v164);
									(v125, v126) = (v166, v165);
									break 'b22;
								}
							}
						} else {
							(v125, v126) = (v57, v58);
							break 'b22;
						}
					}
					v127 = bic_r(v59, v125);
					v128 = any(&v127);
					if v128 {
						(v200, v201, v202) = (v127, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
						'l30: loop {
							'b38: {
								v203 = any(&v200);
								if v203 {
									v211 = clt_r(v201, v108);
									v212 = and_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = lda_u64(a1, v212);
										v217 = add64(v106, splat64(8u64 as u64));
										v221 = lda_u16(add64(v217, cat_w(mul_r(splat(2u32 as u32), v201), R([vdupq_n_u32(0); 1]))), v212);
										v223 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v212, a0, a2, v221);
										v225 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v212, v216, 0u32, v202, v223);
										v226 = bsl_w(v212, v225, v202);
										v227 = bic_r(v212, v125);
										v228 = any(&v227);
										if v228 {
											v232 = bsl_r(v227, add_r(v201, splat(1u32 as u32)), v201);
											(v200, v201, v202) = (v227, v232, v226);
											continue 'l30;
										} else {
											v205 = v226;
											break 'b38;
										}
									} else {
										v205 = v202;
										break 'b38;
									}
								} else {
									v205 = v202;
									break 'b38;
								}
							}
							v206 = lda_u64(a1, v127);
							v207 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v127, v206, 0u32, 0u32, v205);
							v208 = v207;
							(v235, v236, v237, v238) = (v127, splat(0u32 as u32), v126, v125);
							'l44: loop {
								'b52: {
									v239 = any(&v235);
									if v239 {
										v246 = v208;
										v249 = clt_r(v236, (lo::<1, 2>(v246)));
										v250 = and_r(v235, v249);
										v251 = any(&v250);
										if v251 {
											v254 = lda_u64(a1, v250);
											v258 = i131407c22659f3bd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v250, v254, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v246, (32u64 as u32) % 64))), v236));
											v259 = i1baa779add20618c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v250, a0, a1, v258, a2);
											v260 = v259;
											v261 = and_r(v250, v260);
											v262 = bsl_r(v261, v258, v237);
											v263 = orr_r(v238, v261);
											v264 = bic_r(v250, v263);
											v265 = any(&v264);
											if v265 {
												v269 = bsl_r(v264, add_r(v236, splat(1u32 as u32)), v236);
												(v235, v236, v237, v238) = (v264, v269, v262, v263);
												continue 'l44;
											} else {
												(v241, v242) = (v263, v262);
												break 'b52;
											}
										} else {
											(v241, v242) = (v238, v237);
											break 'b52;
										}
									} else {
										(v241, v242) = (v238, v237);
										break 'b52;
									}
								}
								v243 = bic_r(v127, v241);
								v244 = bsl_r(v243, splat(4294967295u32 as u32), v242);
								v43 = v244;
								break 'b5;
							}
						}
					} else {
						v43 = v126;
						break 'b5;
					}
				} else {
					v43 = v58;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i563abf29f006d5a2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v20, v24, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `pl_fold`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic11cb1c97567070c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v117: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v172: R<2>;
	let mut v273: bool;
	let mut v188: bool;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v190: R<1>;
	let mut v268: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v294: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	let mut v232: R<1>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v333: bool;
	let mut v354: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v418: R<1>;
	let mut v359: bool;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v361: R<1>;
	let mut v450: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v452: R<2>;
	let mut v453: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v481: u32;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v542: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v553: R<2>;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v407: R<1>;
	let mut v559: R<1>;
	v10 = k;
	v45 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v47 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v49 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v51 = add_r(splat(v49 as u32), mul_r(splat(4u32 as u32), a4));
	v54 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v51), 1);
	v55 = add_r(v47, splat(416u32 as u32));
	v57 = add64(splat64(a3 as u64), cat_w(v55, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v55); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v59 = add_r(v54, splat(16u32 as u32));
	v62 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v59), 1);
	v63 = add_r(v54, splat(20u32 as u32));
	v66 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v63), 1);
	v67 = add_r(v54, splat(36u32 as u32));
	v70 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v67), 1);
	v71 = add_r(v54, splat(24u32 as u32));
	v74 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v71), 1);
	v75 = ceq_r(v66, splat(0u32 as u32));
	v76 = v75;
	v77 = bic_r(v10, v76);
	v80 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v70)), splat(12u32 as u32));
	v83 = ld_u32(base_on(&v77, 0u64.wrapping_add((a1 as u64))), ix_on(v77, v80), 1);
	v86 = orr_r(v75, cne_r(v83, splat(0u32 as u32)));
	v87 = and_r(v10, v86);
	v88 = bic_r(v10, v87);
	v89 = any(&v88);
	if v89 {
		v91 = fla(cx.fp as u64 + 9472, 64);
		v92 = fla(cx.fp as u64 + 11520, 64);
		i7dc7f62417ab835b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v88, a0, a1, a2, a3, a4, v54);
		v94 = fla(cx.fp as u64 + 28672, 64);
		cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v88, 64);
		cpy(at((cx.fp as u64 + 9472), iota(0), 64), at((cx.fp as u64 + 11520), iota(0), 64), &v88, 64);
		v97 = add_r(v47, splat(424u32 as u32));
		v98 = add_r(v97, splat(0u32 as u32));
		v101 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v88, v98), 1);
		v103 = ne64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
		v104 = add_r(v97, splat(4u32 as u32));
		v107 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v88, v104), 1);
		v108 = add_r(v54, splat(48u32 as u32));
		(v111, v112, v113, v114) = (v88, splat(0u32 as u32), splat64(0u64 as u64), v108);
		'l3: loop {
			'b8: {
				v115 = any(&v111);
				if v115 {
					v119 = clt_r(v112, v74);
					v120 = clt_r(v112, splat(64u32 as u32));
					v122 = and_r(v119, v120);
					v123 = and_r(v111, v122);
					v124 = any(&v123);
					if v124 {
						'b13: {
							v127 = v120;
							v128 = and_r(v123, v127);
							v129 = bic_r(v123, v127);
							v130 = mul_r(splat(4u32 as u32), v112);
							v131 = add_r(v97, v130);
							v134 = ld_u32(base_on(&v128, 0u64.wrapping_add((a3 as u64))), ix_on(v128, v131), 1);
							v136 = bsl_w(v129, splat64(0u64 as u64), cat_w(v134, R([vdupq_n_u32(0); 1])));
							v138 = add_r(add_r(v47, splat(680u32 as u32)), v130);
							v141 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v123, v138), 1);
							v142 = cat_w(v141, R([vdupq_n_u32(0); 1]));
							v144 = lt64(splat64(0u64 as u64), v136);
							v145 = and_r(v123, v144);
							v146 = any(&v145);
							if v146 {
								v149 = add64(v136, v142);
								v151 = v113;
								v152 = add64(v151, v149);
								v154 = lt64(v152, v151);
								v155 = bic_r(v145, v154);
								v157 = bsl_w(v145, bsl_w(v155, v152, splat64(18446744073709551615u64 as u64)), v113);
								v158 = add_r(v114, splat(16u32 as u32));
								v161 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v145, v158), 1);
								v163 = sx64(v161);
								v164 = add_r(v114, splat(20u32 as u32));
								v167 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v145, v164), 1);
								v169 = sx64(v167);
								(v185, v186, v187) = (v145, splat(0u32 as u32), splat(4294967295u32 as u32));
								'l12: loop {
									'b25: {
										v188 = any(&v185);
										if v188 {
											v197 = fla(cx.fp as u64 + 9524, 64);
											v198 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
											v199 = clt_r(v186, v198);
											v202 = and_r(v199, ceq_r(v187, splat(4294967295u32 as u32)));
											v203 = and_r(v185, v202);
											v204 = any(&v203);
											if v204 {
												'b35: {
													v207 = fla(cx.fp as u64 + 9496, 64);
													v208 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 64);
													v209 = fla(cx.fp as u64 + 9504, 64);
													v210 = ld_u64(((cx.fp as u64 + 9504)) as *const u8, iota(0), 64);
													v211 = idf01ae9c0ba3de7a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v203, a0, v208, v210, v186);
													v212 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v203, a0, v45, v211, 2u32);
													v213 = eq64(v212, v163);
													v214 = v213;
													v215 = and_r(v203, v214);
													v216 = any(&v215);
													if v216 {
														v219 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v215, a0, v45, v211, 3u32);
														v221 = bsl_r(v215, eq64(v219, v169), v213);
														v224 = v221;
														break 'b35;
													} else {
														v224 = v213;
														break 'b35;
													}
												}
												v225 = v224;
												v226 = and_r(v203, v225);
												v227 = bsl_r(v226, v186, v187);
												v228 = bic_r(v203, v87);
												v229 = any(&v228);
												if v229 {
													v232 = bsl_r(v228, add_r(v186, splat(1u32 as u32)), v186);
													(v185, v186, v187) = (v228, v232, v227);
													continue 'l12;
												} else {
													v190 = v227;
													break 'b25;
												}
											} else {
												v190 = v187;
												break 'b25;
											}
										} else {
											v190 = v187;
											break 'b25;
										}
									}
									v191 = bic_r(v145, v87);
									v193 = cne_r(v190, splat(4294967295u32 as u32));
									v194 = and_r(v191, v193);
									v195 = any(&v194);
									if v195 {
										v235 = add_r(v47, splat(936u32 as u32));
										v237 = add_r(v235, mul_r(splat(8u32 as u32), v190));
										v239 = add64(splat64(a3 as u64), cat_w(v237, R([vdupq_n_u32(0); 1])));
										v240 = add_r(v112, splat(1u32 as u32));
										v242 = clt_r(v240, splat(64u32 as u32));
										v243 = and_r(v194, v242);
										v244 = bic_r(v194, v242);
										v246 = add_r(v97, mul_r(splat(4u32 as u32), v240));
										v249 = ld_u32(base_on(&v243, 0u64.wrapping_add((a3 as u64))), ix_on(v243, v246), 1);
										v252 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v194, bsl_w(v244, splat64(0u64 as u64), cat_w(v249, R([vdupq_n_u32(0); 1]))), 65536u64);
										{ let i = words1(v237); stj_u64(v194, bsl_w(v194, { let w0 = l64(v252); let w1 = l64(v136); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v255 = add_r(v47, splat(1448u32 as u32));
										v257 = add_r(v255, mul_r(splat(4u32 as u32), v190));
										v259 = add64(splat64(a3 as u64), cat_w(v257, R([vdupq_n_u32(0); 1])));
										v260 = add_r(v114, splat(28u32 as u32));
										v263 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v194, v260), 1);
										{ let i = words1(v257); stj_u32(v194, v263, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v172 = v157;
										break 'b13;
									} else {
										v172 = v157;
										break 'b13;
									}
								}
							} else {
								v172 = v113;
								break 'b13;
							}
						}
						v173 = add_r(v114, splat(8u32 as u32));
						v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v123, v173), 1);
						v181 = bsl_r(v123, add_r(v114, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v176)))), v114);
						v182 = bic_r(v123, v87);
						v183 = any(&v182);
						if v183 {
							v268 = bsl_r(v182, add_r(v112, splat(1u32 as u32)), v112);
							(v111, v112, v113, v114) = (v182, v268, v172, v181);
							continue 'l3;
						} else {
							v117 = v172;
							break 'b8;
						}
					} else {
						v117 = v113;
						break 'b8;
					}
				} else {
					v117 = v113;
					break 'b8;
				}
			}
			(v271, v272) = (v88, splat(0u32 as u32));
			'l11: loop {
				'b22: {
					v273 = any(&v271);
					if v273 {
						v280 = clt_r(v272, add_r(v74, splat(1u32 as u32)));
						v283 = and_r(v280, clt_r(v272, splat(64u32 as u32)));
						v284 = and_r(v271, v283);
						v285 = any(&v284);
						if v285 {
							v288 = mul_r(splat(4u32 as u32), v272);
							v289 = add_r(v97, v288);
							{ let i = words1(v289); stj_u32(v284, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v294 = add_r(add_r(v47, splat(680u32 as u32)), v288);
							{ let i = words1(v294); stj_u32(v284, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v298 = bic_r(v284, v87);
							v299 = any(&v298);
							if v299 {
								v303 = bsl_r(v298, add_r(v272, splat(1u32 as u32)), v272);
								(v271, v272) = (v298, v303);
								continue 'l11;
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
				'b34: {
					v275 = v103;
					v276 = and_r(v88, v275);
					v277 = any(&v276);
					if v277 {
						v306 = add_r(v47, splat(420u32 as u32));
						{ let i = words1(v306); stj_u32(v276, v107, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v310 = add_r(v47, splat(408u32 as u32));
						{ let i = words1(v310); stj_u64(v276, v117, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b34;
					} else {
						break 'b34;
					}
				}
				'b42: {
					v316 = add_r(v47, splat(16u32 as u32));
					v319 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v88, v316), 1);
					v321 = ceq_r(v319, splat(0u32 as u32));
					v322 = and_r(v88, v321);
					v323 = bic_r(v88, v321);
					v324 = any(&v322);
					if v324 {
						'b43: {
							v327 = cne_r(v62, splat(4294967295u32 as u32));
							v328 = and_r(v322, v327);
							v329 = any(&v328);
							if v329 {
								v335 = fla(cx.fp as u64 + 15360, 4);
								v336 = fla(cx.fp as u64 + 15616, 4);
								v337 = i09ee20f8e32a922f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v328, splat64(a0 as u64), v91, v62, v335, v336);
								v338 = cne_r(v337, splat(4294967295u32 as u32));
								v339 = v338;
								v340 = and_r(v328, v339);
								v341 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(8 * r))));
								v343 = and_r(v338, cne_r(v341, splat(4294967295u32 as u32)));
								v344 = v343;
								v345 = and_r(v328, v344);
								v346 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(8 * r))));
								v347 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
								v350 = bsl_r(v328, and_r(v343, cne_r(v346, v347)), splat(if false { u32::MAX } else { 0 }));
								v353 = v350;
								break 'b43;
							} else {
								v353 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						v354 = fla(cx.fp as u64 + 15360, 4);
						{ let i = words1(iota(0)); stj_u32(v322, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v357, v358) = (v322, v353);
						'l46: loop {
							'b57: {
								v359 = any(&v357);
								if v359 {
									v367 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
									v368 = fla(cx.fp as u64 + 9524, 64);
									v369 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
									v370 = clt_r(v367, v369);
									v373 = and_r(v370, ceq_r(v358, R([vdupq_n_u32(0); 1])));
									v374 = and_r(v357, v373);
									v375 = any(&v374);
									if v375 {
										'b65: {
											v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
											v379 = cne_r(v378, v62);
											v380 = v379;
											v381 = and_r(v374, v380);
											v382 = any(&v381);
											if v382 {
												v385 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
												v386 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v381, splat64(a0 as u64), v91, v385);
												v387 = bsl_r(v381, v386, v379);
												v390 = v387;
												break 'b65;
											} else {
												v390 = v379;
												break 'b65;
											}
										}
										'b77: {
											v391 = v390;
											v392 = and_r(v374, v391);
											v393 = any(&v392);
											if v393 {
												v395 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
												v396 = (((cx.fp as u64 + 15360).wrapping_add(first(&v392) as u64 * 4)) as *const u32).read_unaligned();
												v397 = i1b67c67646063a98(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v392, splat64(a0 as u64), v91, v396);
												v399 = bsl_r(v392, lt64(splat64(0u64 as u64), v397), v390);
												v402 = v399;
												break 'b77;
											} else {
												v402 = v390;
												break 'b77;
											}
										}
										v403 = bsl_r(v374, v402, v358);
										v404 = bic_r(v374, v87);
										v405 = any(&v404);
										if v405 {
											v407 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v404, add_r(v407, splat(1u32 as u32)), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v357, v358) = (v404, v403);
											continue 'l46;
										} else {
											v361 = v403;
											break 'b57;
										}
									} else {
										v361 = v358;
										break 'b57;
									}
								} else {
									v361 = v358;
									break 'b57;
								}
							}
							v362 = bic_r(v322, v87);
							v363 = v361;
							v364 = and_r(v362, v363);
							v365 = bsl_r(v364, splat(1u32 as u32), splat(0u32 as u32));
							v332 = v365;
							break 'b42;
						}
					} else {
						v332 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b49: {
					v333 = any(&v323);
					if v333 {
						v413 = cne_r(v319, splat(4u32 as u32));
						v414 = and_r(v323, v413);
						v415 = any(&v414);
						if v415 {
							v420 = add_r(v47, splat(408u32 as u32));
							v423 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v414, v420), 1);
							v424 = add_r(v47, splat(0u32 as u32));
							v427 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v414, v424), 1);
							v428 = v427;
							v429 = add_r(v47, splat(420u32 as u32));
							v432 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v414, v429), 1);
							v433 = cat_w(v432, R([vdupq_n_u32(0); 1]));
							v434 = v428;
							v436 = lt64(splat64(1u64 as u64), v433);
							v437 = bic_r(v414, v436);
							v439 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v414, v434, bsl_w(v437, splat64(1u64 as u64), v433));
							v441 = lt64(splat64(1u64 as u64), v423);
							v442 = bic_r(v414, v441);
							v443 = bsl_w(v442, splat64(1u64 as u64), v423);
							(v446, v447, v448, v449) = (v414, splat(0u32 as u32), v443, splat(if false { u32::MAX } else { 0 }));
							'l52: loop {
								'b64: {
									v450 = any(&v446);
									if v450 {
										v457 = fla(cx.fp as u64 + 9524, 64);
										v458 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
										v460 = clt_r(v447, v458);
										v461 = and_r(v446, v460);
										v462 = any(&v461);
										if v462 {
											'b74: {
												v465 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v461, splat64(a0 as u64), v91, v447);
												v467 = ceq_r(v465, R([vdupq_n_u32(0); 1]));
												v468 = and_r(v461, v467);
												v469 = bic_r(v461, v468);
												v470 = bic_r(v469, v87);
												v471 = any(&v470);
												if v471 {
													'b78: {
														v474 = add_r(v47, splat(152u32 as u32));
														v476 = add_r(v474, mul_r(splat(4u32 as u32), v447));
														v479 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v470, v476), 1);
														v480 = cat_w(v479, R([vdupq_n_u32(0); 1]));
														v481 = (words1(v447)[first(&v470)] as u32);
														v482 = i1b67c67646063a98(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v470, splat64(a0 as u64), v91, v481);
														v483 = lt64(splat64(0u64 as u64), v480);
														v486 = and_r(v483, lt64(v480, v482));
														v487 = and_r(v470, v486);
														v488 = any(&v487);
														if v488 {
															v496 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v487, v448, v482);
															v498 = bsl_w(v487, bsl_w(v487, { let w0 = l64(v496); let w1 = l64(v480); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v448);
															v501 = v498;
															break 'b78;
														} else {
															v501 = v448;
															break 'b78;
														}
													}
													v502 = eq64(v423, splat64(0u64 as u64));
													v503 = v502;
													v504 = and_r(v470, v503);
													v506 = add_r(add_r(v47, splat(88u32 as u32)), v447);
													v509 = ld_u8(base_on(&v504, 0u64.wrapping_add((a3 as u64))), ix_on(v504, v506), 1);
													v512 = and_r(v502, cne_r(v509, splat(0u32 as u32)));
													v513 = v512;
													v514 = and_r(v470, v513);
													v516 = lt64(splat64(1u64 as u64), v480);
													v517 = bic_r(v514, v516);
													v522 = and_r(v512, ge64(v482, mul64(splat64(2u64 as u64), bsl_w(v517, splat64(1u64 as u64), v480))));
													v523 = and_r(v470, v522);
													v524 = bsl_r(v523, splat(if true { u32::MAX } else { 0 }), v449);
													(v491, v492) = (v501, v524);
													break 'b74;
												} else {
													(v491, v492) = (v448, v449);
													break 'b74;
												}
											}
											v493 = bic_r(v461, v87);
											v494 = any(&v493);
											if v494 {
												v527 = bsl_r(v493, add_r(v447, splat(1u32 as u32)), v447);
												(v446, v447, v448, v449) = (v493, v527, v491, v492);
												continue 'l52;
											} else {
												(v452, v453) = (v491, v492);
												break 'b64;
											}
										} else {
											(v452, v453) = (v448, v449);
											break 'b64;
										}
									} else {
										(v452, v453) = (v448, v449);
										break 'b64;
									}
								}
								v454 = bic_r(v414, v87);
								v455 = any(&v454);
								if v455 {
									'b83: {
										v530 = and_r(v454, v275);
										v531 = any(&v530);
										if v531 {
											'b86: {
												v534 = lt64(v439, splat64(250u64 as u64));
												v536 = and_r(v534, ge64(v423, splat64(250u64 as u64)));
												v537 = v536;
												v538 = bic_r(v530, v537);
												v539 = any(&v538);
												if v539 {
													v553 = i40def9c6e6698b67(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v538, 8u64, v439);
													v555 = bsl_r(v538, lt64(v553, v423), v536);
													v558 = v555;
													break 'b86;
												} else {
													v558 = v536;
													break 'b86;
												}
											}
											v559 = bsl_r(v530, v558, v103);
											v542 = v559;
											break 'b83;
										} else {
											v542 = v103;
											break 'b83;
										}
									}
									v543 = v542;
									v544 = and_r(v454, v543);
									v545 = bic_r(v454, v543);
									v546 = bsl_r(v544, splat(2u32 as u32), v332);
									v549 = orr_r(ge64(v452, splat64(250u64 as u64)), v453);
									v550 = and_r(v545, v549);
									v551 = bsl_r(v550, splat(1u32 as u32), v546);
									v418 = v551;
									break 'b49;
								} else {
									v418 = v332;
									break 'b49;
								}
							}
						} else {
							v418 = v332;
							break 'b49;
						}
					} else {
						v418 = v332;
						break 'b49;
					}
				}
				if v89 {
					{ let i = words1(v55); stj_u32(v88, v418, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic154a3e9d5e3bb46(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v35 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v36 = i208777c4101dedc7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v35);
			v38 = ceq_r(v36, splat(4294967295u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v39, a0, v35, v36, a4);
				v47 = bsl_w(v39, v46, splat64((0i64 as i64) as u64));
				v44 = v47;
				break 'b5;
			} else {
				v44 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v42 = i187b891596120ee4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1941d70578c9e0d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1de310265428731(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i715e15ce7201b5c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic217bcebc75d2990(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v140: i64;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	v4 = k;
	v25 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v29 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v31 = add64(splat64(a1 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v29); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v33 = add_r(v29, splat(4u32 as u32));
	v35 = add64(splat64(a1 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v33); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v37 = add_r(v29, splat(8u32 as u32));
	v39 = add64(splat64(a1 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v37); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v41 = add_r(v29, splat(12u32 as u32));
	v43 = add64(splat64(a1 as u64), cat_w(v41, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v41); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v45 = i858d6bd3e9e4465c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v47 = ceq_r(v45, splat(4294967295u32 as u32));
	v48 = and_r(v4, v47);
	v49 = bic_r(v4, v48);
	v50 = any(&v49);
	if v50 {
		v52 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v25, a2, 0u32);
		v53 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v25, a2, 1u32);
		v54 = i7bfc73fba0bbd425(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, a1, v52, v53);
		v55 = if0d80599351800c9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v52, v53, true, (0i64 as i64), (0i64 as i64));
		(v58, v59, v60, v61, v62, v63, v64, v65, v66, v67) = (v49, v55, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v68 = any(&v58);
				if v68 {
					v77 = cne_r(v59, splat(4294967295u32 as u32));
					v78 = and_r(v58, v77);
					v79 = any(&v78);
					if v79 {
						'b13: {
							v82 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v78, a0, v27, v59, 2u32);
							v83 = bsl_w(v78, v82, v60);
							v84 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v78, a0, v27, v59, 3u32);
							v85 = bsl_w(v78, v84, v61);
							v86 = bsl_r(v78, splat(if false { u32::MAX } else { 0 }), v62);
							v87 = i52b18dd1e90a7dd1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v78, a0, v52, v53, v83, v85);
							v89 = bsl_r(v78, add_r(v63, splat(1u32 as u32)), v63);
							v91 = bsl_r(v78, add_r(v64, v87), v64);
							v92 = cgt_r(v87, splat(16u32 as u32));
							v95 = and_r(v92, ceq_r(v65, splat(0u32 as u32)));
							v96 = and_r(v78, v95);
							v97 = bsl_r(v96, splat(2u32 as u32), v65);
							v98 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v78, a0, v27, v59, 4u32);
							v100 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
							v103 = eq64(v98, splat64(((v100 as i64)) as u64));
							v104 = and_r(v78, v103);
							v105 = bic_r(v78, v104);
							v106 = bic_r(v105, v48);
							v107 = any(&v106);
							if v107 {
								v111 = bsl_r(v106, add_r(v66, splat(1u32 as u32)), v66);
								v112 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, a0, v27, v59, 5u32);
								v113 = i0094954b5bae17ba(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, splat64(a1 as u64), v112, v87);
								v115 = ceq_r(v113, splat(4294967295u32 as u32));
								v116 = and_r(v106, v115);
								v117 = bic_r(v106, v115);
								v119 = bsl_r(v116, add_r(v67, splat(1u32 as u32)), v67);
								v120 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
								v122 = and_r(v120, cne_r(v113, splat(6u32 as u32)));
								v125 = and_r(v122, ceq_r(v97, splat(0u32 as u32)));
								v126 = and_r(v117, v125);
								v127 = bsl_r(v126, splat(3u32 as u32), v97);
								(v130, v131, v132) = (v127, v111, v119);
								break 'b13;
							} else {
								(v130, v131, v132) = (v97, v66, v67);
								break 'b13;
							}
						}
						v133 = bic_r(v78, v48);
						v134 = any(&v133);
						if v134 {
							v136 = ia3fd6ddd1ba5577c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v133, a0, v52, v53, v86, v83, v85);
							v137 = bsl_r(v133, v136, v59);
							(v58, v59, v60, v61, v62, v63, v64, v65, v66, v67) = (v133, v137, v83, v85, v86, v89, v91, v130, v131, v132);
							continue 'l3;
						} else {
							(v70, v71, v72, v73, v74) = (v89, v130, v91, v131, v132);
							break 'b8;
						}
					} else {
						(v70, v71, v72, v73, v74) = (v63, v65, v64, v66, v67);
						break 'b8;
					}
				} else {
					(v70, v71, v72, v73, v74) = (v63, v65, v64, v66, v67);
					break 'b8;
				}
			}
			if v50 {
				'b18: {
					v140 = ((-1i64 as i32) as i64);
					v141 = ifaacd404b8b2a529(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v52, v53, v140, v140);
					v143 = cgt_r(v70, splat(64u32 as u32));
					v144 = and_r(v49, v143);
					v145 = bic_r(v49, v143);
					v146 = bsl_r(v144, splat(1u32 as u32), v71);
					v147 = cgt_r(v141, splat(16u32 as u32));
					v150 = and_r(v147, ceq_r(v146, splat(0u32 as u32)));
					v151 = and_r(v145, v150);
					v152 = bsl_r(v151, splat(2u32 as u32), v146);
					v154 = cne_r(v152, splat(0u32 as u32));
					v155 = and_r(v49, v154);
					v156 = any(&v155);
					if v156 {
						{ let i = words1(v41); stj_u32(v155, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v160 = orr_r(v48, v155);
						v163 = v160;
						break 'b18;
					} else {
						v163 = v48;
						break 'b18;
					}
				}
				v164 = bic_r(v49, v163);
				v165 = any(&v164);
				if v165 {
					v167 = v54;
					v168 = bic_r(v164, v167);
					v170 = add_r(v70, bsl_r(v168, splat(1u32 as u32), splat(0u32 as u32)));
					v173 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v170, splat(1u32 as u32))));
					{ let i = words1(v29); stj_u32(v164, add_r(v173, mul_r(splat(4u32 as u32), add_r(v72, v141))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v33); stj_u32(v164, bsl_r(v168, add_r(splat(2u32 as u32), v73), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v37); stj_u32(v164, orr_r(v170, R(core::array::from_fn(|r| vshlq_u32(v74.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic24cbe7da3303a81(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v145: R<1>;
	let mut v149: u64;
	let mut v150: R<1>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v142: R<1>;
	let mut v169: R<1>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v25 = false;
	v26 = a3.wrapping_add(40u32);
	v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = v26.wrapping_add(24u32);
	v38 = (((v35 & ((!7u32)))) as i64);
	v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
	v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
	v49 = (((v48 as u64)) as *const u32).read_unaligned();
	(v51, v52, v53, v54) = (v4, splat(v49 as u32), splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v62, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v66 = (v30 as u64);
				v67 = shl64(v65, (v66 as u32) % 64);
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 1]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<1, 2>(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
					(v91, v92, v93, v94) = (v79, splat(0u32 as u32), v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(v92, splat(v34 as u32));
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v109 = add_r(splat(v45 as u32), mul_r(v92, splat(776u32 as u32)));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i5aac3bafc79ba964(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 1])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v142 = bsl_r(v125, add_r(v92, splat(1u32 as u32)), v92);
										(v91, v92, v93, v94) = (v125, v142, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v145 = add_r(v52, splat(1u32 as u32));
								(((v48 as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v99)] as u32));
								v149 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
								v150 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-2))));
								v154 = shl64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v150, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), (v66 as u32) % 64);
								v156 = cat_w(and_r(v145, splat(3)), R([vdupq_n_u32(0); 1]));
								(((v149 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(add64(v154, mul64(v156, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), v150), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))))))))[last(&v99)] as u32));
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v169 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
							(v51, v52, v53, v54) = (v99, v169, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v174 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v175.wrapping_add(a4));
				v178 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v181 = v178;
				break 'b12;
			} else {
				v181 = v58;
				break 'b12;
			}
		}
		return v181;
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic255666fa239d544(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = i4a97e3440db9c17e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic284bb4d573c635b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a5)[first(&v1)] as u64);
		v21 = eq64(a5, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				if a3 {
					v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v36 = v32;
					break 'b6;
				} else {
					v34 = lda_u32(a1, v1);
					v36 = v34;
					break 'b6;
				}
			}
			'b9: {
				if a3 {
					v38 = lda_u32(a1, v1);
					v43 = v38;
					break 'b9;
				} else {
					v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v43 = v41;
					break 'b9;
				}
			}
			'b12: {
				v44 = iba5d80a6beaf10c5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v36, a4);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v46 = v45;
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					v50 = iba5d80a6beaf10c5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, v43, a4);
					v51 = bsl_r(v47, v50, v45);
					v54 = v51;
					break 'b12;
				} else {
					v54 = v45;
					break 'b12;
				}
			}
			v55 = v54;
			v56 = and_r(v1, v55);
			v57 = bic_r(v1, v56);
			v58 = any(&v57);
			if v58 {
				'b17: {
					v60 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v57, a0, v36, a4, splat(a2 as u32));
					sta_u64(a5, v57, v60);
					v62 = lda_u64(a5, v57);
					v63 = (words1(v43)[first(&v57)] as u32);
					v64 = ic90e962bf523a495(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v57, a0, v63, a2, v62);
					v66 = ceq_r(cne_r(v64, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
					v67 = v66;
					v68 = and_r(v57, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(a5, v68);
						v73 = (words1(v36)[first(&v68)] as u32);
						v74 = ic90e962bf523a495(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v68, a0, v73, a2, v72);
						v76 = bsl_r(v68, ceq_r(v74, a4), v66);
						v79 = v76;
						break 'b17;
					} else {
						v79 = v66;
						break 'b17;
					}
				}
				v80 = bsl_r(v57, v79, splat(if false { u32::MAX } else { 0 }));
				v29 = v80;
				break 'b5;
			} else {
				v29 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v27 = i6a7866ea63fb6171(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, a2, a3, a4, v19);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2bf6fdc45a9bf92(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v19 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla(cx.fp as u64 + 6400, 368);
			v12 = fla(cx.fp as u64 + 18176, 368);
			i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
			v14 = fla(cx.fp as u64 + 61440, 368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
			v17 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v11);
			v19 = v17;
			break 'b3;
		}
	}
	return v19;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2ce3421db5bdc38(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words1(splat(a1 as u32)); let ys = [0; 8]; let b = bits(&v3); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words1(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 8]; let b = bits(&v22); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					(v38, v39) = (v22, 4294967295u32);
					break 'b6;
				} else {
					(v38, v39) = (v6, v7);
					break 'b6;
				}
			}
			v40 = bic_r(v3, v38);
			v41 = bsl_r(v40, v18, splat(v39 as u32));
			v27 = v41;
			break 'b5;
		} else {
			v25 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2e1cbaca89bf2ce(cx: Cx) {
	let mut v6: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v123: u32;
	let mut v124: bool;
	let mut v138: R<1>;
	let mut v135: u32;
	let mut v136: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v139: bool;
	let mut v147: R<1>;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v155: u32;
	let mut v149: i32;
	let mut v151: R<1>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u32;
	let mut v220: bool;
	let mut v222: u32;
	let mut v229: u32;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v271: u32;
	let mut v278: u32;
	let mut v273: u32;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v279: u32;
	let mut v280: u32;
	let mut v247: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v249: R<1>;
	let mut v320: R<2>;
	let mut v321: u64;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v325: u32;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: u32;
	let mut v294: bool;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v250: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v296: R<1>;
	let mut v268: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v297: u32;
	let mut v315: R<1>;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
		v7 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as u64);
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v50 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v10 as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v56 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v60 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 >= v60)) {
				return;
			} else {
				v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v70 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 >= v70)) {
					return;
				} else {
					v74 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v79 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v74 >= v79)) {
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
	v84 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v85 = iota(cx.lid0);
	v86 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v87 = (cx.fp as u64 + 16896);
	v88 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v7, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33);
	v90 = (cx.fp as u64 + 66048);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v84);
	if ((v93 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v93);
			v101 = v8.wrapping_add((((v93.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v104 = v9.wrapping_add(((v93.wrapping_mul(v52) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = v11.wrapping_add(v110);
			v112 = v12.wrapping_add(v110);
			v113 = v84.wrapping_sub(v97);
			v115 = ceq_r(v85, splat(0u32 as u32));
			v116 = any(&v115);
			if v116 {
				'b17: {
					v118 = v40.wrapping_add(0u64);
					v123 = (((v111.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v124 = (v113 >= v123);
					if v124 {
						v138 = splat(if v124 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v135 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v136 = (v135 != 0u32);
							if v136 {
								v147 = splat(if v136 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v143 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v115, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
								v147 = v145;
								break 'b24;
							}
						}
						v149 = (words1(and_r(v147, splat(1)))[first(&v115)] as i32);
						v151 = bsl_r(v115, splat(if ((v149 != 0)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
						v138 = v151;
						break 'b17;
					}
				}
				'b27: {
					v139 = (words1(v138)[first(&v115)] != 0);
					if v139 {
						v155 = 1u32;
						break 'b27;
					} else {
						v155 = 0u32;
						break 'b27;
					}
				}
				(((v118 as u64)) as *mut u32).write_unaligned(v155);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v129 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v130 = (v129 != 0u32);
		if v130 {
			return;
		} else {
			'b28: {
				v159 = fla(cx.fp as u64 + 29184, 216);
				v160 = fla(cx.fp as u64 + 36096, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v101, v104, true);
				v162 = fla(cx.fp as u64 + 69120, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 69120), iota(0), 216), &v6, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v6, 216);
				v165 = fla(cx.fp as u64 + 43008, 64);
				v166 = v101.wrapping_add(4u64);
				v167 = (((v166 as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v167);
				v169 = fla(cx.fp as u64 + 29396, 216);
				v170 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v171 = (((cx.fp as u64 + 29396).wrapping_add(first(&v6) as u64 * 216)) as *const u32).read_unaligned();
				v172 = fla(cx.fp as u64 + 45056, 64);
				v174 = splat(if ((v168 == v168)) { u32::MAX } else { 0 });
				v175 = bic_r(v6, v174);
				v176 = any(&v175);
				if v176 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, splat64(v168 as u64), splat(v171 as u32));
					v179 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				} else {
					i52579fc71ee38056(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v168, v171);
					v183 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v6, 64);
			v187 = (((v166 as u64)) as *const u32).read_unaligned();
			v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v187);
			(v190, v191, v192) = (0u32, 0u32, 0u32);
			'l29: loop {
				'b32: {
					v195 = add_r(splat(v113.wrapping_mul(64u32).wrapping_add(v190) as u32), v85);
					v197 = clt_r(add_r(splat(v190 as u32), v85), splat(64u32 as u32));
					v198 = v197;
					v199 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
					v202 = and_r(v197, clt_r(v195, v199));
					v203 = bic_r(v6, v202);
					v204 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
					v205 = fla(cx.fp as u64 + 43032, 64);
					v206 = ld_u32(((cx.fp as u64 + 43032)) as *const u8, iota(0), 64);
					v211 = lda_u32(add64(v204, cat_w(add_r(v206, mul_r(splat(4u32 as u32), v195)), R([vdupq_n_u32(0); 1]))), v202);
					v212 = bsl_r(v203, splat((0i64 as i32) as u32), v211);
					v214 = cne_r(v212, splat((0i64 as i32) as u32));
					v215 = bic_r(v6, v214);
					v216 = bsl_r(v215, splat(0u32 as u32), splat(1u32 as u32));
					v217 = and_r(v85, splat(7));
					v218 = R(core::array::from_fn(|r| vshlq_u32(v85.0[r], vdupq_n_s32(-3))));
					v219 = v86.checked_div(8u32).unwrap_or(0);
					v220 = (v219 <= 1u32);
					if v220 {
						v222 = { let v = words1(v216); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v229 = v222;
						break 'b32;
					} else {
						'b37: {
							v224 = { let v = words1(v216); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v226 = ceq_r(v217, splat(0u32 as u32));
							v227 = any(&v226);
							if v227 {
								{ let i = words1(v218); stj_u32(v226, splat(v224 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						(v244, v245, v246) = (v6, v217, splat(0u32 as u32));
						'l41: loop {
							'b52: {
								v247 = any(&v244);
								if v247 {
									v254 = clt_r(v245, splat(v219 as u32));
									v255 = and_r(v244, v254);
									v256 = any(&v255);
									if v256 {
										v262 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v255, v245), 4);
										v264 = bsl_r(v255, add_r(v246, v262), v246);
										if v256 {
											v268 = bsl_r(v255, add_r(v245, splat(8u32 as u32)), v245);
											(v244, v245, v246) = (v255, v268, v264);
											continue 'l41;
										} else {
											v249 = v264;
											break 'b52;
										}
									} else {
										v249 = v246;
										break 'b52;
									}
								} else {
									v249 = v246;
									break 'b52;
								}
							}
							v250 = { let v = words1(v249); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v229 = v250;
							break 'b32;
						}
					}
				}
				'b38: {
					v230 = v191.wrapping_add(v229);
					v232 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v233 = bic_r(v6, v232);
					v234 = bsl_r(v233, splat(0u32 as u32), splat(1u32 as u32));
					if v220 {
						v271 = { let v = words1(v234); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v278 = v271;
						break 'b38;
					} else {
						'b44: {
							v273 = { let v = words1(v234); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v275 = ceq_r(v217, splat(0u32 as u32));
							v276 = any(&v275);
							if v276 {
								{ let i = words1(v218); stj_u32(v275, splat(v273 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b44;
							} else {
								break 'b44;
							}
						}
						(v291, v292, v293) = (v6, v217, splat(0u32 as u32));
						'l49: loop {
							'b59: {
								v294 = any(&v291);
								if v294 {
									v301 = clt_r(v292, splat(v219 as u32));
									v302 = and_r(v291, v301);
									v303 = any(&v302);
									if v303 {
										v309 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v302, v292), 4);
										v311 = bsl_r(v302, add_r(v293, v309), v293);
										if v303 {
											v315 = bsl_r(v302, add_r(v292, splat(8u32 as u32)), v292);
											(v291, v292, v293) = (v302, v315, v311);
											continue 'l49;
										} else {
											v296 = v311;
											break 'b59;
										}
									} else {
										v296 = v293;
										break 'b59;
									}
								} else {
									v296 = v293;
									break 'b59;
								}
							}
							v297 = { let v = words1(v296); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v278 = v297;
							break 'b38;
						}
					}
				}
				v279 = v192.wrapping_add(v278);
				v280 = v190.wrapping_add(v86);
				if ((v280 < 64u32)) {
					(v190, v191, v192) = (v280, v230, v279);
					continue 'l29;
				} else {
					if v116 {
						v320 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v321 = (((cx.fp as u64 + 43008).wrapping_add(first(&v115) as u64 * 64)) as *const u64).read_unaligned();
						v322 = fla(cx.fp as u64 + 43036, 64);
						v323 = ld_u32(((cx.fp as u64 + 43036)) as *const u8, iota(0), 64);
						v324 = (((cx.fp as u64 + 43036).wrapping_add(first(&v115) as u64 * 64)) as *const u32).read_unaligned();
						v325 = 4u32.wrapping_mul(v113);
						(((v321.wrapping_add(((v324.wrapping_add(v325) as u64))) as u64)) as *mut u32).write_unaligned(v230);
						v330 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v331 = (((cx.fp as u64 + 43008).wrapping_add(first(&v115) as u64 * 64)) as *const u64).read_unaligned();
						v332 = fla(cx.fp as u64 + 43040, 64);
						v333 = ld_u32(((cx.fp as u64 + 43040)) as *const u8, iota(0), 64);
						v334 = (((cx.fp as u64 + 43040).wrapping_add(first(&v115) as u64 * 64)) as *const u32).read_unaligned();
						(((v331.wrapping_add(((v334.wrapping_add(v325) as u64))) as u64)) as *mut u32).write_unaligned(v279);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `wv_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic33ba23a8c275837(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v18: u32;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v138: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: u64;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: u64;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: u64;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: u64;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: u64;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v281: R<2>;
	let mut v285: R<2>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	'b5: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = 0u32;
		v25 = (l64(a0)[first(&v2)] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = (l64(a1)[first(&v2)] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v2, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a2)[first(&v2)] as u64);
		v36 = eq64(a2, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a3)[first(&v2)] as u64);
		v41 = eq64(a3, splat64(v39 as u64));
		v42 = bic_r(v2, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a4)[first(&v2)] as u64);
		v46 = eq64(a4, splat64(v44 as u64));
		v47 = bic_r(v2, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a5)[first(&v2)] as u64);
		v51 = eq64(a5, splat64(v49 as u64));
		v52 = bic_r(v2, v51);
		v53 = orr_r(v48, v52);
		v54 = (l64(a6)[first(&v2)] as u64);
		v56 = eq64(a6, splat64(v54 as u64));
		v57 = bic_r(v2, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a7)[first(&v2)] as u64);
		v61 = eq64(a7, splat64(v59 as u64));
		v62 = bic_r(v2, v61);
		v63 = orr_r(v58, v62);
		v64 = any(&v63);
		if v64 {
			'b6: {
				v68 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 1]))), v2);
				v69 = ceq_r(v68, splat(6u32 as u32));
				v72 = orr_r(v69, ceq_r(v68, splat(8u32 as u32)));
				v73 = and_r(v2, v72);
				v74 = any(&v73);
				if v74 {
					v80 = idf60db5d2ae507db(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v73, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, splat64(0u64 as u64), splat(0u32 as u32));
					(v83, v84) = (v73, v80);
					break 'b6;
				} else {
					(v83, v84) = (v14, splat(v18 as u32));
					break 'b6;
				}
			}
			v85 = bic_r(v2, v83);
			v86 = any(&v85);
			if v86 {
				'b13: {
					v88 = add64(a7, splat64(324u64 as u64));
					v89 = lda_u32(v88, v85);
					v96 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v89, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v85);
					v97 = i5d834b8bb1a14319(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v85, a1, v96);
					v99 = ceq_r(v97, splat(0u32 as u32));
					v100 = and_r(v85, v99);
					v101 = any(&v100);
					if v101 {
						v104 = ceq_r(v68, splat(3u32 as u32));
						v107 = orr_r(v104, ceq_r(v68, splat(4u32 as u32)));
						v108 = and_r(v100, v107);
						v109 = bsl_r(v108, splat(1u32 as u32), v84);
						v110 = orr_r(v83, v108);
						v111 = bic_r(v100, v110);
						v112 = any(&v111);
						if v112 {
							'b18: {
								v120 = cne_r(v68, splat(1u32 as u32));
								v123 = and_r(v120, cne_r(v68, splat(2u32 as u32)));
								v124 = and_r(v111, v123);
								v125 = any(&v124);
								if v125 {
									v128 = idf60db5d2ae507db(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v124, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, splat64(0u64 as u64), splat(0u32 as u32));
									v129 = bsl_r(v124, v128, v109);
									v130 = orr_r(v110, v124);
									(v133, v134) = (v130, v129);
									break 'b18;
								} else {
									(v133, v134) = (v110, v109);
									break 'b18;
								}
							}
							v135 = bic_r(v111, v133);
							v136 = any(&v135);
							if v136 {
								'b31: {
									v138 = lda_u32(v88, v135);
									v145 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v138, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v135);
									v146 = fla(cx.fp as u64 + 9984, 168);
									v147 = fla(cx.fp as u64 + 15360, 168);
									v148 = (l64(a0)[first(&v135)] as u64);
									v150 = eq64(a0, splat64(v148 as u64));
									v151 = bic_r(v135, v150);
									v152 = (l64(a2)[first(&v135)] as u64);
									v154 = eq64(a2, splat64(v152 as u64));
									v155 = bic_r(v135, v154);
									v156 = orr_r(v151, v155);
									v157 = (l64(a3)[first(&v135)] as u64);
									v159 = eq64(a3, splat64(v157 as u64));
									v160 = bic_r(v135, v159);
									v161 = orr_r(v156, v160);
									v162 = any(&v161);
									if v162 {
										if3bb9de0bfaf2e15(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v135, a0, a2, v145, a3);
										v166 = fla(cx.fp as u64 + 40448, 168);
										cpy(at((cx.fp as u64 + 15360), iota(0), 168), at((cx.fp as u64 + 40448), iota(0), 168), &v135, 168);
										break 'b31;
									} else {
										i57b911f0981acc7d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v135, v148, v152, v145, v157);
										v170 = fla(cx.fp as u64 + 40448, 168);
										cpy(at((cx.fp as u64 + 15360), iota(0), 168), at((cx.fp as u64 + 40448), iota(0), 168), &v135, 168);
										break 'b31;
									}
								}
								cpy(at((cx.fp as u64 + 9984), iota(0), 168), at((cx.fp as u64 + 15360), iota(0), 168), &v135, 168);
								v180 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v145), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v135);
								v182 = i92a4c3c455726ac4(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v135, a1, v146, v180, a7, a8, a9);
								v183 = bsl_r(v135, v182, v134);
								v184 = orr_r(v133, v135);
								(v115, v116) = (v184, v183);
								break 'b13;
							} else {
								(v115, v116) = (v133, v134);
								break 'b13;
							}
						} else {
							(v115, v116) = (v110, v109);
							break 'b13;
						}
					} else {
						(v115, v116) = (v83, v84);
						break 'b13;
					}
				}
				v117 = bic_r(v85, v115);
				v118 = any(&v117);
				if v118 {
					'b25: {
						v187 = ceq_r(v68, splat(1u32 as u32));
						v188 = and_r(v117, v187);
						v189 = any(&v188);
						if v189 {
							'b28: {
								v192 = fla(cx.fp as u64 + 9728, 280);
								v193 = (l64(a0)[first(&v188)] as u64);
								v195 = eq64(a0, splat64(v193 as u64));
								v196 = bic_r(v188, v195);
								v197 = (l64(a1)[first(&v188)] as u64);
								v199 = eq64(a1, splat64(v197 as u64));
								v200 = bic_r(v188, v199);
								v201 = orr_r(v196, v200);
								v202 = (l64(a4)[first(&v188)] as u64);
								v204 = eq64(a4, splat64(v202 as u64));
								v205 = bic_r(v188, v204);
								v206 = orr_r(v201, v205);
								v207 = (l64(a7)[first(&v188)] as u64);
								v209 = eq64(a7, splat64(v207 as u64));
								v210 = bic_r(v188, v209);
								v211 = orr_r(v206, v210);
								v212 = (l64(a6)[first(&v188)] as u64);
								v214 = eq64(a6, splat64(v212 as u64));
								v215 = bic_r(v188, v214);
								v216 = orr_r(v211, v215);
								v217 = any(&v216);
								if v217 {
									i09a80e36369e292b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v188, a0, a1, a4, a7, a8, a6);
									v226 = fla(cx.fp as u64 + 46080, 280);
									cpy(at((cx.fp as u64 + 9728), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v188, 280);
									break 'b28;
								} else {
									i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v188, v193, v197, v202, v207, a8, v212);
									v230 = fla(cx.fp as u64 + 46080, 280);
									cpy(at((cx.fp as u64 + 9728), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v188, 280);
									break 'b28;
								}
							}
							v233 = ie074910ca225f7c3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v188, v192, a9);
							v234 = bsl_r(v188, v233, v116);
							v235 = orr_r(v115, v188);
							(v220, v221) = (v235, v234);
							break 'b25;
						} else {
							(v220, v221) = (v115, v116);
							break 'b25;
						}
					}
					v222 = bic_r(v117, v220);
					v223 = any(&v222);
					if v223 {
						'b36: {
							v238 = ceq_r(v68, splat(2u32 as u32));
							v239 = and_r(v222, v238);
							v240 = any(&v239);
							if v240 {
								'b37: {
									v243 = fla(cx.fp as u64 + 18688, 4);
									{ let i = words1(iota(0)); stj_u32(v239, splat(0u32 as u32), |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v245 = fla(cx.fp as u64 + 18944, 4);
									{ let i = words1(iota(0)); stj_u32(v239, splat(0u32 as u32), |j| (((cx.fp as u64 + 18944)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v247 = fla(cx.fp as u64 + 19200, 280);
									v248 = (l64(a0)[first(&v239)] as u64);
									v250 = eq64(a0, splat64(v248 as u64));
									v251 = bic_r(v239, v250);
									v252 = (l64(a1)[first(&v239)] as u64);
									v254 = eq64(a1, splat64(v252 as u64));
									v255 = bic_r(v239, v254);
									v256 = orr_r(v251, v255);
									v257 = (l64(a4)[first(&v239)] as u64);
									v259 = eq64(a4, splat64(v257 as u64));
									v260 = bic_r(v239, v259);
									v261 = orr_r(v256, v260);
									v262 = (l64(a7)[first(&v239)] as u64);
									v264 = eq64(a7, splat64(v262 as u64));
									v265 = bic_r(v239, v264);
									v266 = orr_r(v261, v265);
									v267 = (l64(a6)[first(&v239)] as u64);
									v269 = eq64(a6, splat64(v267 as u64));
									v270 = bic_r(v239, v269);
									v271 = orr_r(v266, v270);
									v272 = any(&v271);
									if v272 {
										i09a80e36369e292b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v239, a0, a1, a4, a7, a8, a6);
										v281 = fla(cx.fp as u64 + 46080, 280);
										cpy(at((cx.fp as u64 + 19200), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v239, 280);
										break 'b37;
									} else {
										i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v239, v248, v252, v257, v262, a8, v267);
										v285 = fla(cx.fp as u64 + 46080, 280);
										cpy(at((cx.fp as u64 + 19200), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v239, 280);
										break 'b37;
									}
								}
								v288 = i640bd0a4c8d2b34e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v239, v247, a9, v243, v245);
								v289 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 18688)) as *const u32).add(8 * r))));
								v290 = bsl_r(v239, v289, v221);
								v291 = orr_r(v220, v239);
								(v275, v276) = (v291, v290);
								break 'b36;
							} else {
								(v275, v276) = (v220, v221);
								break 'b36;
							}
						}
						v277 = bic_r(v222, v275);
						v278 = any(&v277);
						if v278 {
							v293 = ceq_r(v68, splat(3u32 as u32));
							v296 = orr_r(v293, ceq_r(v68, splat(4u32 as u32)));
							v297 = and_r(v277, v296);
							v298 = bsl_r(v297, splat(1u32 as u32), v276);
							v299 = orr_r(v275, v297);
							v300 = bic_r(v277, v299);
							v301 = any(&v300);
							if v301 {
								v304 = idf60db5d2ae507db(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v300, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, splat64(0u64 as u64), splat(0u32 as u32));
								v305 = bsl_r(v300, v304, v298);
								v78 = v305;
								break 'b5;
							} else {
								v78 = v298;
								break 'b5;
							}
						} else {
							v78 = v276;
							break 'b5;
						}
					} else {
						v78 = v221;
						break 'b5;
					}
				} else {
					v78 = v116;
					break 'b5;
				}
			} else {
				v78 = v84;
				break 'b5;
			}
		} else {
			v76 = i116b40f1a9e0e9c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v25, v29, v34, v39, v44, v49, v54, v59, a8, a9, a10);
			v78 = v76;
			break 'b5;
		}
	}
	return v78;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3772a77e3af296a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i9aab8c396dbf78f9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3bf94733f23b89a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v55: bool;
	let mut v117: u32;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v114: R<2>;
	v2 = k;
	v19 = (cx.fp as u64 + 6144);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v19 as u64) as *mut u8, 16); }
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v22);
	v24 = fla(cx.fp as u64 + 6912, 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = fla(cx.fp as u64 + 11520, 80);
	i00253b3875d9d246(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v26);
	v29 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v32 = fla(cx.fp as u64 + 7008, 144);
	v33 = (cx.fp as u64 + 6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v34 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v37 = 0u32;
	'l1: loop {
		'b6: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			v44 = splat(if ((v37 < v42)) { u32::MAX } else { 0 });
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v44);
			v47 = (((base_on(&v45, (v19 as u64)) as u64)) as *const u64).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v2, splat((if any(&v46) { 0u32 } else { ((((v47.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32)) }) as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v55 = any(&v2);
			if v55 {
				v117 = v37.wrapping_add(1u32);
				if v55 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v57 = fla(cx.fp as u64 + 7016, 144);
		v58 = (cx.fp as u64 + 6156);
		v59 = (((v58 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v59 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v61 = fla(cx.fp as u64 + 7048, 144);
		v62 = (((v58 as u64)) as *const u32).read_unaligned();
		v63 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v65 = fla(cx.fp as u64 + 19552, 104);
		v66 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v67 = add64(v63, splat64(80u64 as u64));
		v68 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v69 = iaad136ea49dca15e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v23, splat(v62 as u32), v68, v67);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v69, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 7020, 144);
		v73 = fla(cx.fp as u64 + 6960, 144);
		v74 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v75 = fla(cx.fp as u64 + 6956, 144);
		v76 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v74, v76), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v79 = fla(cx.fp as u64 + 7024, 144);
		v80 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v80, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v85 = fla(cx.fp as u64 + 7028, 144);
		v87 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v87 as u32))) as u32), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v91 = fla(cx.fp as u64 + 7032, 144);
		v92 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v92, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v95 = fla(cx.fp as u64 + 7036, 144);
		v96 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v97 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v99 = add_r(mul_r(splat(4u32 as u32), v97), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v96, and_r(v99, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v104 = fla(cx.fp as u64 + 7040, 144);
		v105 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v106 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v105, mul_r(splat(8u32 as u32), v106)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v110 = fla(cx.fp as u64 + 7044, 144);
		v111 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v111, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v114 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3c0fbf765413e26(cx: Cx) {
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
	i7622727f60d1ade3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

