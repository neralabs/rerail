//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77be75d4a1b3ef28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i24f37576cbbca939(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77e9d30aca444804(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<1>, a4: u32, a5: u32, a6: R<2>, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v192: bool;
	let mut v188: R<1>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v106: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v108: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v250: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v218: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v142: bool;
	let mut v138: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v382: bool;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v293: R<1>;
	let mut v170: R<1>;
	let mut v313: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v402: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v413: bool;
	let mut v409: R<1>;
	let mut v445: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v460: R<2>;
	let mut v344: bool;
	let mut v340: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v483: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v441: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v372: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 1]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 352);
											v79 = fla(cx.fp as u64 + 18944, 352);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												i82d938afc9b8b4c9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											} else {
												i62064780ae72fc30(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v80, a1, v84, a3, a5);
												v97 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											}
										}
										cpy(at((cx.fp as u64 + 7680), iota(0), 352), at((cx.fp as u64 + 18944), iota(0), 352), &v59, 352);
										v101 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = i7d97610481e03b40(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
																						} else {
																							break 'b73;
																						}
																					} else {
																						break 'b73;
																					}
																				} else {
																					break 'b73;
																				}
																			}
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 1])))), v144, splat((-1i64 as i32) as u32));
																			ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v191);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 1])))), v194, splat((1i64 as i32) as u32));
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 352);
								v222 = fla(cx.fp as u64 + 18688, 352);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									i82d938afc9b8b4c9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								} else {
									i62064780ae72fc30(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v223, a1, v227, a3, a5);
									v240 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								}
							}
							cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 18688), iota(0), 352), &v68, 352);
							v244 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = i7d97610481e03b40(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 30208, 352);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													i82d938afc9b8b4c9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												} else {
													i62064780ae72fc30(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v280, a1, v284, a3, a5);
													v304 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												}
											}
											cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 30208), iota(0), 352), &v254, 352);
											v308 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = i7d97610481e03b40(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 1])))), v346, splat((-1i64 as i32) as u32));
																			ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = i8aee999e0ca31d8d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 1])))), v415, splat((-1i64 as i32) as u32));
																			ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a2, a3, v454);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 1])))), v457, splat((1i64 as i32) as u32));
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i9c5483e9e2c6d42b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77eabc8de6833719(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v50: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u64;
	let mut v200: bool;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: R<1>;
	v10 = k;
	v50 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64 + 7936);
	v62 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64 + 41984);
	{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
	{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	v67 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(16u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v61, v146);
				v148 = i8d37d02e8d83fdbe(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, splat64(v122 as u64), splat64(v147 as u64), splat64(v125 as u64), v89, v135, 2u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = fla(cx.fp as u64 + 21248, 48);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = fla(cx.fp as u64 + 22784, 48);
						v170 = splat(if ((v160 == v160)) { u32::MAX } else { 0 });
						v171 = bic_r(v153, v170);
						v173 = splat(if ((v163 == v163)) { u32::MAX } else { 0 });
						v174 = bic_r(v153, v173);
						v175 = orr_r(v171, v174);
						v176 = any(&v175);
						if v176 {
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, splat64(v160 as u64), splat64(v163 as u64), 8u32, v165, v167);
							v180 = fla(cx.fp as u64 + 28160, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 28160), iota(0), 48), &v153, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
							v184 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v184 as u64); 16], &v153, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v153, 48);
						v188 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v122 as u64), splat64(v125 as u64), v89, v135);
						v189 = v188;
						v190 = and_r(v153, v189);
						v191 = bic_r(v153, v189);
						v192 = any(&v190);
						if v192 {
							v195 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v196 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v190, v61, v195);
							v199 = v196;
							break 'b20;
						} else {
							v199 = v50;
							break 'b20;
						}
					}
					'b23: {
						v200 = any(&v191);
						if v200 {
							v203 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v191, v61, v203);
							v205 = bsl_w(v191, splat64(v204 as u64), splat64(v199 as u64));
							v208 = v205;
							break 'b23;
						} else {
							v208 = splat64(v199 as u64);
							break 'b23;
						}
					}
					v210 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v210);
					v213 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v213);
					v215 = (((v145 as u64)) as *const u32).read_unaligned();
					v216 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v215);
					v217 = (((v158 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v217);
					v220 = i4820d6c9af9e6472(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v211 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), v157, splat64(v125 as u64), v89, v148, 2u32, v208, and_r(v134, splat(268435455u32 as u32)));
					return ;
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
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77ed21f06d444efd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v97: R<1>;
	let mut v104: u32;
	let mut v111: u32;
	let mut v140: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = v65;
						v67 = and_r(v32, v66);
						v68 = a2.wrapping_add(0u64);
						v69 = (((base_on(&v67, (v68 as u64)) as u64)) as *const u32).read_unaligned();
						v72 = and_r(v65, splat(if ((v69 == 0u32)) { u32::MAX } else { 0 }));
						v73 = and_r(v32, v72);
						v74 = any(&v73);
						if v74 {
							'b16: {
								v76 = a2.wrapping_add(4u64);
								v77 = v24.wrapping_shl(2u32 as u32);
								v78 = (((v48 as u64)) as *const u32).read_unaligned();
								if ((v78 != 0u32)) {
									v85 = bsl_r(v73, splat(1u32 as u32), v39);
									v89 = v85;
									break 'b16;
								} else {
									v87 = bsl_r(v73, splat(0u32 as u32), v39);
									v89 = v87;
									break 'b16;
								}
							}
							'b24: {
								v90 = orr_r(splat(v77 as u32), v89);
								v92 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v92 != 0u32)) {
									v95 = bsl_r(v73, splat(2u32 as u32), v40);
									v99 = v95;
									break 'b24;
								} else {
									v97 = bsl_r(v73, splat(0u32 as u32), v40);
									v99 = v97;
									break 'b24;
								}
							}
							(((v76 as u64)) as *mut u32).write_unaligned((words1(orr_r(v90, v99))[last(&v73)] as u32));
							(((v68 as u64)) as *mut u32).write_unaligned(1u32);
							(v82, v83) = (v89, v99);
							break 'b15;
						} else {
							(v82, v83) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v104 = 0u32;
								'l25: loop {
									'b32: {
										v111 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v111 != 4294967295u32)) {
											v123 = a2.wrapping_add((((72u32.wrapping_add(v111) as u64)).wrapping_mul(4u64)));
											v128 = (((v47.wrapping_add((((60u32.wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v123 as u64)) as *mut u32).write_unaligned(v128);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v33 {
										v132 = v104.wrapping_add(1u32);
										if v33 {
											if ((v132 < v26)) {
												v104 = v132;
												continue 'l25;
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
						} else {
							break 'b23;
						}
					}
					if v33 {
						v140 = v37.wrapping_add(1u32);
						if v33 {
							if ((v140 < v22)) {
								(v37, v38, v39, v40) = (v140, v65, v82, v83);
								continue 'l7;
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
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77fda4e273c9ab3e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v119: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v135: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v167: R<1>;
	let mut v149: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v217: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i0cea48b05781b5c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(splat(a1 as u32), and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = i1338c6a7d2fa28b1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				if ((((((v83 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v95 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
						v96 = bsl_r(v68, v95, splat(0u32 as u32));
						v98 = bsl_w(v68, cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v102 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v68, splat(v102 as u32), splat(0u32 as u32));
						v107 = cne_r(and_r(ceq_r(v103, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v108 = and_r(v68, v107);
						v109 = bic_r(v68, v107);
						v110 = bsl_w(v108, v98, splat64(0u64 as u64));
						v111 = any(&v109);
						if v111 {
							'b17: {
								v125 = cne_r(and_r(ceq_r(v103, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v126 = and_r(v109, v125);
								v127 = bic_r(v109, v125);
								v130 = bsl_w(v126, sx64(v96), splat64(0u64 as u64));
								v131 = any(&v127);
								if v131 {
									'b19: {
										v141 = bsl_r(v127, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v144 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v141), 1);
										v145 = bsl_r(v127, v144, splat(0u32 as u32));
										if v131 {
											(v151, v152, v153, v154, v155, v156, v157, v158) = (v127, splat(0u32 as u32), v145, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v152, v153), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v151, v162);
													v164 = bic_r(v151, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v152, R(core::array::from_fn(|r| vshlq_u32(sub_r(v153, v152).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v175 = bsl_r(v163, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v154);
														v177 = add_r(add_r(v141, v175), splat(8u32 as u32));
														v180 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v177), 1);
														v182 = and_r(cle_r(v180, a3), splat(1));
														v183 = add_r(v173, splat(1u32 as u32));
														v185 = cne_r(v182, splat((0i64 as i32) as u32));
														v186 = and_r(v163, v185);
														v187 = bic_r(v163, v185);
														v189 = bsl_r(v187, v152, bsl_r(v186, v183, v155));
														v191 = bsl_r(v187, v173, bsl_r(v186, v153, v156));
														v192 = bsl_r(v163, v189, v152);
														v193 = bsl_r(v163, v191, v153);
														(v196, v197, v198, v199, v200) = (v192, v193, v175, v189, v191);
														break 'b24;
													} else {
														(v196, v197, v198, v199, v200) = (v152, v153, v154, v155, v156);
														break 'b24;
													}
												}
												v201 = bsl_r(v164, v196, v157);
												v202 = orr_r(v158, v164);
												v203 = bic_r(v151, v202);
												v204 = any(&v203);
												if v204 {
													(v151, v152, v153, v154, v155, v156, v157, v158) = (v203, v196, v197, v198, v199, v200, v201, v202);
													continue 'l18;
												} else {
													v167 = v201;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v131 {
										v210 = add_r(add_r(v141, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v213 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v210), 1);
										v217 = bsl_w(v127, orr_r(shl64(cat_w(v213, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v98), v130);
										v148 = v217;
										break 'b17;
									} else {
										v148 = v130;
										break 'b17;
									}
								} else {
									v148 = v130;
									break 'b17;
								}
							}
							v149 = bsl_w(v109, v148, v110);
							v134 = v149;
							break 'b14;
						} else {
							v134 = v110;
							break 'b14;
						}
					}
					v135 = bsl_w(v68, v134, splat64(0u64 as u64));
					v118 = v135;
					break 'b11;
				} else {
					v115 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
					v116 = bsl_w(v68, v115, splat64(0u64 as u64));
					v118 = v116;
					break 'b11;
				}
			}
			v119 = bsl_w(v68, v118, v78);
			v91 = v119;
			break 'b8;
		} else {
			v91 = v78;
			break 'b8;
		}
	}
	return v91;
}

/// `src_written`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78054d33ea983d7a(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v35: R<1>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v68: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v81: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v106: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	'b4: {
		v6 = k;
		v9 = 0u32;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v6, splat(0u32 as u32), splat(v9 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = add64(a0, splat64(184u64 as u64));
						v42 = lda_u64(v41, v29);
						v44 = lda_u32(add64(v42, splat64(24u64 as u64)), v29);
						v46 = clt_r(v30, v44);
						v47 = and_r(v29, v46);
						v48 = any(&v47);
						if v48 {
							v51 = lda_u64(v41, v47);
							v56 = lda_u32(add64(v51, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v47);
							v57 = bsl_r(v47, v56, v31);
							v58 = ceq_r(v57, splat(8u32 as u32));
							v60 = orr_r(v58, ceq_r(v57, splat(16u32 as u32)));
							v62 = orr_r(v60, ceq_r(v57, splat(32u32 as u32)));
							v68 = bsl_r(v47, and_r(v32, orr_r(v62, ceq_r(and_r(v57, splat(((!6u32)) as u32)), splat(1u32 as u32)))), v32);
							if v48 {
								v72 = bsl_r(v47, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v47, v72, v57, v68);
								continue 'l3;
							} else {
								v35 = v68;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				v36 = add64(a0, splat64(184u64 as u64));
				v37 = lda_u64(v36, v6);
				v39 = lda_u32(add64(v37, splat64(12u64 as u64)), v6);
				(v75, v76, v77, v78) = (v6, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(v9 as u32));
				'l12: loop {
					'b17: {
						v79 = any(&v75);
						if v79 {
							v92 = lda_u64(v36, v75);
							v94 = lda_u32(add64(v92, splat64(24u64 as u64)), v75);
							v96 = clt_r(v76, v94);
							v97 = and_r(v75, v96);
							v98 = any(&v97);
							if v98 {
								'b22: {
									v101 = v77;
									v102 = bic_r(v97, v101);
									v103 = any(&v102);
									if v103 {
										v106 = lda_u64(v36, v102);
										v111 = lda_u32(add64(v106, cat_w(add_r(splat(64u32 as u32), mul_r(v76, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v102);
										v112 = bsl_r(v102, v111, v78);
										v114 = bsl_r(v102, ceq_r(v112, splat(32u32 as u32)), v77);
										(v117, v118) = (v114, v112);
										break 'b22;
									} else {
										(v117, v118) = (v77, v78);
										break 'b22;
									}
								}
								v119 = bsl_r(v97, v117, v77);
								if v98 {
									v122 = bsl_r(v97, add_r(v76, splat(1u32 as u32)), v76);
									(v75, v76, v77, v78) = (v97, v122, v119, v118);
									continue 'l12;
								} else {
									v81 = v119;
									break 'b17;
								}
							} else {
								v81 = v77;
								break 'b17;
							}
						} else {
							v81 = v77;
							break 'b17;
						}
					}
					v83 = and_r(v35, cle_r(v39, splat(3u32 as u32)));
					v87 = and_r(v83, ceq_r(and_r(ceq_r(v39, splat(2u32 as u32)), v81), R([vdupq_n_u32(0); 1])));
					v88 = v87;
					v89 = and_r(v6, v88);
					v90 = any(&v89);
					if v90 {
						v125 = lda_u64(v36, v89);
						v127 = lda_u32(add64(v125, splat64(0u64 as u64)), v89);
						v129 = bsl_r(v89, cle_r(v127, splat(16u32 as u32)), v87);
						v27 = v129;
						break 'b4;
					} else {
						v27 = v87;
						break 'b4;
					}
				}
			}
		} else {
			v25 = ic9f04f01bdb36707(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18);
			v27 = splat(if v25 { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v27;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i782d900c7d56293c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	v1 = k;
	v8 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = i9339c965ca3cd1ab(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7846e38ca8e24ef5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v24: bool;
	let mut v29: i64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v68: u8;
	let mut v60: u64;
	let mut v61: u32;
	let mut v66: u8;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u32;
	let mut v77: u32;
	let mut v81: bool;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v103: u8;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v116: u8;
	let mut v119: u8;
	let mut v140: u32;
	let mut v141: i64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: u8;
	let mut v129: u8;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: i64;
	let mut v155: i64;
	let mut v159: u64;
	let mut v160: bool;
	let mut v132: u32;
	let mut v165: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: i64;
	let mut v191: bool;
	let mut v198: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v250: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v255: i64;
	let mut v264: bool;
	let mut v265: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v207: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: i64;
	let mut v221: i64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v228: u32;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v270: R<1>;
	let mut v266: bool;
	let mut v545: u32;
	let mut v547: bool;
	let mut v550: bool;
	let mut v235: u32;
	let mut v278: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v301: R<1>;
	let mut v302: u64;
	let mut v303: u64;
	let mut v304: bool;
	let mut v305: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v551: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v306: bool;
	let mut v369: u64;
	let mut v377: R<1>;
	let mut v378: u64;
	let mut v379: bool;
	let mut v380: bool;
	let mut v381: R<1>;
	let mut v373: bool;
	let mut v374: R<1>;
	let mut v288: u64;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v280: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v382: bool;
	let mut v375: bool;
	let mut v298: u32;
	let mut v319: u64;
	let mut v321: u64;
	let mut v322: bool;
	let mut v324: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v335: u64;
	let mut v336: u64;
	let mut v339: u64;
	let mut v342: u64;
	let mut v345: u64;
	let mut v346: u64;
	let mut v395: u64;
	let mut v396: i64;
	let mut v397: u64;
	let mut v399: i64;
	let mut v400: bool;
	let mut v404: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v467: bool;
	let mut v468: R<1>;
	let mut v415: u64;
	let mut v418: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v491: R<1>;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: bool;
	let mut v495: R<1>;
	let mut v469: bool;
	let mut v470: R<1>;
	let mut v353: u64;
	let mut v435: R<1>;
	let mut v436: u64;
	let mut v474: u32;
	let mut v496: bool;
	let mut v437: bool;
	let mut v475: u64;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v483: u32;
	let mut v509: u64;
	let mut v511: u64;
	let mut v512: bool;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v445: u64;
	let mut v446: i64;
	let mut v447: u64;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v525: u64;
	let mut v528: u64;
	let mut v529: u64;
	let mut v454: u64;
	let mut v536: u64;
	'b3: {
		v12 = k;
		v22 = 0u8;
		v24 = false;
		v29 = 0i64;
		v42 = (cx.fp as u64 + 1280);
		core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
		(((v42 as u64)) as *mut u64).write_unaligned(a1);
		v45 = (cx.fp as u64 + 1288);
		(((v45 as u64)) as *mut u32).write_unaligned(a2);
		v47 = (cx.fp as u64 + 1292);
		(((v47 as u64)) as *mut u32).write_unaligned(a3);
		v49 = (cx.fp as u64 + 1296);
		(((v49 as u64)) as *mut u8).write_unaligned((true as u8));
		v51 = v42.wrapping_add(8u64);
		v52 = (((v51 as u64)) as *const u32).read_unaligned();
		v53 = v42.wrapping_add(12u64);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		if ((v52 >= v54)) {
			(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v68 = 0u8;
			break 'b3;
		} else {
			v60 = (((v42 as u64)) as *const u64).read_unaligned();
			v61 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(1u32));
			v66 = (((v60.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
			v68 = v66;
			break 'b3;
		}
	}
	'b8: {
		v71 = splat(if ((((v68 as u32)) != 1u32)) { u32::MAX } else { 0 });
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = (((v51 as u64)) as *const u32).read_unaligned();
				v77 = (((v53 as u64)) as *const u32).read_unaligned();
				if ((v76 >= v77)) {
					(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v87 = 0u8;
					break 'b9;
				} else {
					if v74 {
						v93 = (((v42 as u64)) as *const u64).read_unaligned();
						v94 = (((v51 as u64)) as *const u32).read_unaligned();
						(((v51 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(1u32));
						v99 = (((v93.wrapping_add(((v94 as u64))) as u64)) as *const u8).read_unaligned();
						v87 = v99;
						break 'b9;
					} else {
						v87 = v22;
						break 'b9;
					}
				}
			}
			'b15: {
				v88 = (v87 as u32);
				ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, a0);
				v90 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
				(((a0 as u64)) as *mut u64).write_unaligned(v90);
				if v74 {
					(v102, v103) = (0u32, v22);
					'l14: loop {
						'b20: {
							v104 = a0.wrapping_add(80u64);
							v106 = v104.wrapping_add(((v102 as u64)));
							v107 = (((v51 as u64)) as *const u32).read_unaligned();
							v108 = (((v53 as u64)) as *const u32).read_unaligned();
							if ((v107 >= v108)) {
								(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
								v116 = if any(&v73) { 0u8 } else { v103 };
								v119 = v116;
								break 'b20;
							} else {
								if v74 {
									v122 = (((v42 as u64)) as *const u64).read_unaligned();
									v123 = (((v51 as u64)) as *const u32).read_unaligned();
									(((v51 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
									v128 = (((v122.wrapping_add(((v123 as u64))) as u64)) as *const u8).read_unaligned();
									v129 = if any(&v73) { v128 } else { v103 };
									v119 = v129;
									break 'b20;
								} else {
									v119 = v103;
									break 'b20;
								}
							}
						}
						(((v106 as u64)) as *mut u8).write_unaligned(v119);
						if v74 {
							v132 = v102.wrapping_add(1u32);
							if v74 {
								if ((v132 < 256u32)) {
									(v102, v103) = (v132, v119);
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
			'b24: {
				if v74 {
					(v140, v141) = (0u32, v29);
					'l23: loop {
						v142 = a0.wrapping_add(336u64);
						v145 = v142.wrapping_add((((v140 as u64)).wrapping_mul(4u64)));
						v146 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
						v148 = (((v146 as u64)) as u64);
						v150 = (v148.wrapping_shr(1u64 as u32) as i64);
						v155 = if any(&v73) { ((v150 ^ (((((v148 & 1u64)) as i64)).wrapping_neg()))) } else { v141 };
						(((v145 as u64)) as *mut i32).write_unaligned(((v155 as i32)));
						if v74 {
							v165 = v140.wrapping_add(1u32);
							if v74 {
								if ((v165 < 256u32)) {
									(v140, v141) = (v165, v155);
									continue 'l23;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				} else {
					break 'b24;
				}
			}
			v159 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
			v160 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
			if ((!v160)) {
				v81 = false;
				break 'b8;
			} else {
				if v74 {
					'b45: {
						v176 = splat(if ((v88 == 0u32)) { u32::MAX } else { 0 });
						v177 = and_r(v73, v176);
						v178 = bic_r(v73, v176);
						v179 = any(&v177);
						if v179 {
							v183 = splat(if ((v159 > 64u64)) { u32::MAX } else { 0 });
							v184 = and_r(v177, v183);
							v185 = orr_r(v72, v184);
							v186 = bic_r(v177, v185);
							v187 = any(&v186);
							if v187 {
								(v195, v196, v197) = (v186, 0u32, v29);
								'l46: loop {
									v198 = any(&v195);
									if v198 {
										v202 = splat(if ((((v196 as u64)) < v159)) { u32::MAX } else { 0 });
										v203 = and_r(v195, v202);
										v204 = any(&v203);
										if v204 {
											v207 = a0.wrapping_add(1360u64);
											v210 = v207.wrapping_add((((v196 as u64)).wrapping_mul(16u64)));
											v211 = v210.wrapping_add(0u64);
											v212 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v203, v42);
											v214 = (((v212 as u64)) as u64);
											v216 = (v214.wrapping_shr(1u64 as u32) as i64);
											v221 = if any(&v203) { ((v216 ^ (((((v214 & 1u64)) as i64)).wrapping_neg()))) } else { v197 };
											(((v211 as u64)) as *mut i64).write_unaligned(v221);
											v223 = v210.wrapping_add(8u64);
											v224 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v203, v42);
											(((v223 as u64)) as *mut i64).write_unaligned(((v224 as i64)));
											v227 = a0.wrapping_add(16u64);
											v228 = v196.wrapping_add(1u32);
											(((v227 as u64)) as *mut u64).write_unaligned(((v228 as u64)));
											v231 = bic_r(v203, v185);
											v232 = any(&v231);
											if v232 {
												v235 = if any(&v231) { v228 } else { v196 };
												(v195, v196, v197) = (v231, v235, v221);
												continue 'l46;
											} else {
												v190 = v185;
												break 'b45;
											}
										} else {
											v190 = v185;
											break 'b45;
										}
									} else {
										v190 = v185;
										break 'b45;
									}
								}
							} else {
								v190 = v185;
								break 'b45;
							}
						} else {
							v190 = v72;
							break 'b45;
						}
					}
					'b53: {
						v191 = any(&v178);
						if v191 {
							'b58: {
								v239 = splat(if ((v88 == 1u32)) { u32::MAX } else { 0 });
								v240 = and_r(v178, v239);
								v241 = bic_r(v178, v239);
								v242 = any(&v240);
								if v242 {
									'b64: {
										v250 = a0.wrapping_add(24u64);
										v251 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, v42);
										v253 = (((v251 as u64)) as u64);
										v255 = (v253.wrapping_shr(1u64 as u32) as i64);
										(((v250 as u64)) as *mut i64).write_unaligned(((v255 ^ (((((v253 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											(v276, v277) = (v240, 0u32);
											'l63: loop {
												'b75: {
													v278 = any(&v276);
													if v278 {
														v283 = splat(if ((v277 < 4096u32)) { u32::MAX } else { 0 });
														v284 = and_r(v276, v283);
														v285 = any(&v284);
														if v285 {
															v288 = a0.wrapping_add(2384u64);
															(((v288.wrapping_add((((v277 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															v293 = bic_r(v284, v190);
															v294 = any(&v293);
															if v294 {
																v298 = if any(&v293) { v277.wrapping_add(1u32) } else { v277 };
																(v276, v277) = (v293, v298);
																continue 'l63;
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													} else {
														break 'b75;
													}
												}
												v280 = bic_r(v240, v190);
												v270 = v280;
												break 'b64;
											}
										} else {
											v270 = v240;
											break 'b64;
										}
									}
									v271 = a0.wrapping_add(32u64);
									v272 = a0.wrapping_add(40u64);
									if any(&v270) { (((v272 as u64)) as *mut u64).write_unaligned(0u64); }
									if any(&v270) { (((v271 as u64)) as *mut u64).write_unaligned(0u64); }
									(v301, v302, v303, v304, v305) = (v270, 0u64, 0u64, false, v190);
									'l70: loop {
										'b84: {
											v306 = any(&v301);
											if v306 {
												v314 = splat(if ((v302 < v159)) { u32::MAX } else { 0 });
												v315 = and_r(v301, v314);
												v316 = any(&v315);
												if v316 {
													'b98: {
														v319 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v315, v42);
														v321 = if any(&v315) { v303.wrapping_add(v319) } else { v303 };
														v322 = (v302 > 0u64);
														v324 = (v322 & ((v319 == 0u64)));
														v327 = splat(if ((v324 | ((v321 >= 4096u64)))) { u32::MAX } else { 0 });
														v328 = and_r(v315, v327);
														v329 = if any(&v328) { false } else { v304 };
														v330 = orr_r(v305, v328);
														v331 = bic_r(v315, v330);
														v332 = any(&v331);
														if v332 {
															v335 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v331, v42);
															v336 = a0.wrapping_add(2384u64);
															v339 = v336.wrapping_add((((v321 as u64)).wrapping_mul(4u64)));
															(((v339 as u64)) as *mut u32).write_unaligned(((v335 as u32)));
															v342 = (((v271 as u64)) as *const u64).read_unaligned();
															(((v271 as u64)) as *mut u64).write_unaligned(v342.wrapping_add(1u64));
															v345 = v335.wrapping_mul(v335);
															v346 = (((v272 as u64)) as *const u64).read_unaligned();
															(((v272 as u64)) as *mut u64).write_unaligned(v346.wrapping_add(v345));
															break 'b98;
														} else {
															break 'b98;
														}
													}
													if v332 {
														v353 = if any(&v331) { v302.wrapping_add(1u64) } else { v302 };
														(v301, v302, v303, v304, v305) = (v331, v353, v321, v329, v330);
														continue 'l70;
													} else {
														(v308, v309) = (v330, v329);
														break 'b84;
													}
												} else {
													(v308, v309) = (v305, v304);
													break 'b84;
												}
											} else {
												(v308, v309) = (v305, v304);
												break 'b84;
											}
										}
										v310 = bic_r(v270, v308);
										v311 = any(&v310);
										if v311 {
											(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
											(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
											(v264, v265) = (v309, v308);
											break 'b58;
										} else {
											(v264, v265) = (v309, v308);
											break 'b58;
										}
									}
								} else {
									(v264, v265) = (false, v190);
									break 'b58;
								}
							}
							v266 = any(&v241);
							if v266 {
								'b79: {
									v363 = splat(if ((v88 == 2u32)) { u32::MAX } else { 0 });
									v364 = and_r(v241, v363);
									v365 = bic_r(v241, v363);
									v366 = any(&v364);
									if v366 {
										v369 = (cx.fp as u64 + 2560);
										{ let f = [(v42 as u64); 16]; core::ptr::copy(f[first(&v364)] as *const u8, (v369 as u64) as *mut u8, 24); }
										(v377, v378, v379, v380, v381) = (v364, 0u64, v24, v264, v265);
										'l78: loop {
											'b95: {
												v382 = any(&v377);
												if v382 {
													v390 = splat(if ((v378 < v159)) { u32::MAX } else { 0 });
													v391 = and_r(v377, v390);
													v392 = any(&v391);
													if v392 {
														v395 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v391, v42);
														v396 = (v395 as i64);
														v397 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v391, v42);
														v399 = (((v396 as u64)) as i64);
														v400 = (v399 >= (0i64 as i64));
														v404 = if any(&v391) { ((v400 & ((((v399 as u64)) < 4294967296u64)))) } else { v379 };
														v406 = splat(if ((!v404)) { u32::MAX } else { 0 });
														v407 = and_r(v391, v406);
														v408 = if any(&v407) { false } else { v380 };
														v409 = orr_r(v381, v407);
														v410 = bic_r(v391, v409);
														v411 = any(&v410);
														if v411 {
															v415 = if any(&v410) { v378.wrapping_add(1u64) } else { v378 };
															(v377, v378, v379, v380, v381) = (v410, v415, v404, v408, v409);
															continue 'l78;
														} else {
															(v384, v385) = (v409, v408);
															break 'b95;
														}
													} else {
														(v384, v385) = (v381, v380);
														break 'b95;
													}
												} else {
													(v384, v385) = (v381, v380);
													break 'b95;
												}
											}
											v386 = bic_r(v364, v384);
											v387 = any(&v386);
											if v387 {
												v418 = (v159 > 1024u64);
												v419 = splat(if v418 { u32::MAX } else { 0 });
												v420 = bic_r(v386, v419);
												v421 = ((((base_on(&v420, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
												v424 = splat(if ((v418 | ((!v421)))) { u32::MAX } else { 0 });
												v425 = and_r(v386, v424);
												v426 = if any(&v425) { false } else { v385 };
												v427 = orr_r(v384, v425);
												v428 = bic_r(v386, v427);
												v429 = any(&v428);
												if v429 {
													ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v428, a0);
													(v435, v436) = (v428, 0u64);
													'l113: loop {
														v437 = any(&v435);
														if v437 {
															v440 = splat(if ((v436 < v159)) { u32::MAX } else { 0 });
															v441 = and_r(v435, v440);
															v442 = any(&v441);
															if v442 {
																v445 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, v369);
																v446 = (v445 as i64);
																v447 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, v369);
																i90dd40ddba607d7e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, a0, v446, v447);
																v449 = bic_r(v441, v427);
																v450 = any(&v449);
																if v450 {
																	v454 = if any(&v449) { v436.wrapping_add(1u64) } else { v436 };
																	(v435, v436) = (v449, v454);
																	continue 'l113;
																} else {
																	(v373, v374) = (v426, v427);
																	break 'b79;
																}
															} else {
																(v373, v374) = (v426, v427);
																break 'b79;
															}
														} else {
															(v373, v374) = (v426, v427);
															break 'b79;
														}
													}
												} else {
													(v373, v374) = (v426, v427);
													break 'b79;
												}
											} else {
												(v373, v374) = (v385, v384);
												break 'b79;
											}
										}
									} else {
										(v373, v374) = (v264, v265);
										break 'b79;
									}
								}
								v375 = any(&v365);
								if v375 {
									'b105: {
										v458 = splat(if ((v88 == 3u32)) { u32::MAX } else { 0 });
										v459 = and_r(v365, v458);
										v460 = bic_r(v365, v458);
										v461 = any(&v459);
										if v461 {
											'b112: {
												if ((!a4)) {
													if v461 {
														v474 = 0u32;
														'l114: loop {
															v475 = a0.wrapping_add(51536u64);
															(((v475.wrapping_add((((v474 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															if v461 {
																v483 = v474.wrapping_add(1u32);
																if v461 {
																	if ((v483 < 8192u32)) {
																		v474 = v483;
																		continue 'l114;
																	} else {
																		(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																		break 'b112;
																	}
																} else {
																	(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																	break 'b112;
																}
															} else {
																(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																break 'b112;
															}
														}
													} else {
														(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
														break 'b112;
													}
												} else {
													(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
													break 'b112;
												}
											}
											'l112: loop {
												'b123: {
													v496 = any(&v491);
													if v496 {
														v504 = splat(if ((v492 < v159)) { u32::MAX } else { 0 });
														v505 = and_r(v491, v504);
														v506 = any(&v505);
														if v506 {
															'b136: {
																v509 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v505, v42);
																v511 = if any(&v505) { v493.wrapping_add(v509) } else { v493 };
																v512 = (v492 > 0u64);
																v514 = (v512 & ((v509 == 0u64)));
																v517 = splat(if ((v514 | ((v511 >= 8192u64)))) { u32::MAX } else { 0 });
																v518 = and_r(v505, v517);
																v519 = if any(&v518) { false } else { v494 };
																v520 = orr_r(v495, v518);
																v521 = bic_r(v505, v520);
																v522 = any(&v521);
																if v522 {
																	v525 = a0.wrapping_add(51536u64);
																	v528 = v525.wrapping_add((((v511 as u64)).wrapping_mul(4u64)));
																	v529 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v521, v42);
																	(((v528 as u64)) as *mut u32).write_unaligned(((v529 as u32)));
																	break 'b136;
																} else {
																	break 'b136;
																}
															}
															if v522 {
																v536 = if any(&v521) { v492.wrapping_add(1u64) } else { v492 };
																(v491, v492, v493, v494, v495) = (v521, v536, v511, v519, v520);
																continue 'l112;
															} else {
																(v498, v499) = (v520, v519);
																break 'b123;
															}
														} else {
															(v498, v499) = (v495, v494);
															break 'b123;
														}
													} else {
														(v498, v499) = (v495, v494);
														break 'b123;
													}
												}
												v500 = bic_r(v459, v498);
												v501 = any(&v500);
												if v501 {
													(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
													(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
													(v467, v468) = (v499, v498);
													break 'b105;
												} else {
													(v467, v468) = (v499, v498);
													break 'b105;
												}
											}
										} else {
											(v467, v468) = (v373, v374);
											break 'b105;
										}
									}
									v469 = if any(&v460) { false } else { v467 };
									v470 = orr_r(v468, v460);
									(v245, v246) = (v470, v469);
									break 'b53;
								} else {
									(v245, v246) = (v374, v373);
									break 'b53;
								}
							} else {
								(v245, v246) = (v265, v264);
								break 'b53;
							}
						} else {
							(v245, v246) = (v190, false);
							break 'b53;
						}
					}
					'b67: {
						v247 = bic_r(v73, v245);
						v248 = ((((base_on(&v247, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
						if v248 {
							v545 = (((base_on(&v247, (v45 as u64)) as u64)) as *const u32).read_unaligned();
							v547 = if any(&v247) { ((v545 == a3)) } else { v248 };
							v550 = v547;
							break 'b67;
						} else {
							v550 = v248;
							break 'b67;
						}
					}
					v551 = if any(&v247) { v550 } else { v246 };
					v81 = v551;
					break 'b8;
				} else {
					v81 = false;
					break 'b8;
				}
			}
		} else {
			v81 = false;
			break 'b8;
		}
	}
	return v81;
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i787b403e57db3d5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = fla(cx.fp as u64 + 39424, 208);
				cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v46, 208);
				v51 = fla(cx.fp as u64 + 39608, 208);
				v52 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v46);
				v55 = add_r(v54, splat(8u32 as u32));
				v56 = fla(cx.fp as u64 + 25088, 216);
				v57 = (l64(v10)[first(&v46)] as u64);
				v59 = eq64(v10, splat64(v57 as u64));
				v60 = bic_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v67 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v71 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v71 as u64); 16], &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v74 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v75 = fla(cx.fp as u64 + 32000, 216);
				if v61 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v78 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v82 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v82 as u64); 16], &v46, 216);
					break 'b12;
				}
			}
			v86 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v87 = add_r(v74, v86);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v46, 64);
			v89 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v46);
			v92 = mul_r(v87, v91);
			v94 = cgt_r(v55, v92);
			v95 = bic_r(v46, v94);
			v97 = bsl_r(v46, bsl_r(v95, v92, v55), splat(0u32 as u32));
			v64 = v97;
			break 'b8;
		} else {
			v64 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v64;
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78833929ffe65c23(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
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

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78944e236953e8a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ia76aaace7db9cdcd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = ibfe20c69678db7cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7924df658adcfc78(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v150: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v156: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v123);
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = v124.wrapping_add(((((v126 as u32)) as u64)));
					if v101 {
						v150 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v150)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = v121.wrapping_add(v135);
								v138 = (((v129.wrapping_add(v135) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								if v101 {
									v156 = v132.wrapping_add(1u32);
									if v101 {
										if ((v156 < v150)) {
											v132 = v156;
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v141);
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, v144);
				v147 = (((v145.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v142, v147);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i792d9707bed581a7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5ac8227e1156f468(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i793f7625d79e2902(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
			v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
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
			v44 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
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

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a45ecb08f379ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i1180bea76cbd38fa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i6ff0a4d6096d0813(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

